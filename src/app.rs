//! The state of the running meter and the window procedure that drives it.

use core::cell::{Cell, RefCell};
use core::mem::zeroed;
use core::ptr::{null, null_mut};
use core::sync::atomic::{AtomicU32, Ordering};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

use perftray::cpu_usage::{CpuLoad, CpuTimes, CpuUsage, compute};

use crate::autostart::Autostart;
use crate::history_popup::{self, HISTORY_SECONDS, HistoryPopup, HistoryView};
use crate::meter_icon::{Frame, MeterCanvas};
use crate::overlay::Overlays;
use crate::power::{self, DisplayState, DisplayWatch};
use crate::settings::{self, LONGEST_SMOOTHING_SECONDS, SMOOTHING_CHOICES};
use crate::system;
use crate::tray::TrayIcon;
use crate::win32::*;

/// The first tooltip. Windows keeps the tooltip of the first add as the name of the icon.
const APP_NAME: &str = "PerfTray";
const TIMER_ID: usize = 1;
const SAMPLE_INTERVAL_MS: u32 = 1000;
const TIMER_TOLERANCE_MS: u32 = 100;
/// A longer time between samples means that the samples stopped: display off, standby, or a
/// suspended process. The window then starts again, so that no value averages that time.
const MAX_SAMPLE_GAP: Duration = Duration::from_secs(3);
/// A click on the tray icon first closes an open popup, because the popup loses the focus.
/// A click that arrives this soon after the close must not open the popup again.
const CLICK_AFTER_CLOSE: Duration = Duration::from_millis(400);
const TRAY_CALLBACK: u32 = WM_APP + 1;

const CMD_OPEN_TASK_MANAGER: usize = 1;
const CMD_START_WITH_WINDOWS: usize = 2;
const CMD_ABOUT: usize = 3;
const CMD_EXIT: usize = 4;
const CMD_SHOW_ON_ALL_SCREENS: usize = 5;
/// The command of the smoothing choice of N seconds is this base plus N.
const CMD_SMOOTHING_BASE: usize = 100;

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    static MAIN_WINDOW: Cell<HWND> = const { Cell::new(null_mut()) };
    static TIMER_RUNNING: Cell<bool> = const { Cell::new(false) };
    // Windows sends these messages, so they can arrive while a handler uses the app.
    // The handlers only set a flag, and the next sample applies it.
    static THEME_CHANGED: Cell<bool> = const { Cell::new(false) };
    static TASKBAR_RESTARTED: Cell<bool> = const { Cell::new(false) };
    static POPUP_CLOSED_AT: Cell<Option<Instant>> = const { Cell::new(None) };
    /// The shell sends a button-up after a double-click. That click must not toggle the popup.
    static IGNORE_NEXT_CLICK: Cell<bool> = const { Cell::new(false) };
}

static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

pub fn start(hwnd: HWND) {
    let taskbar_created = wide("TaskbarCreated");
    TASKBAR_CREATED.store(unsafe { RegisterWindowMessageW(taskbar_created.as_ptr()) }, Ordering::Relaxed);
    MAIN_WINDOW.set(hwnd);
    let app = App::new(hwnd);
    APP.with(|cell| *cell.borrow_mut() = Some(app));
    start_timer(hwnd);
}

fn start_timer(hwnd: HWND) {
    if !TIMER_RUNNING.replace(true) {
        unsafe { SetCoalescableTimer(hwnd, TIMER_ID, SAMPLE_INTERVAL_MS, null(), TIMER_TOLERANCE_MS) };
    }
}

fn stop_timer(hwnd: HWND) {
    if TIMER_RUNNING.replace(false) {
        unsafe { KillTimer(hwnd, TIMER_ID) };
    }
}

struct App {
    smoothing_seconds: u32,
    cpu: CpuUsage,
    cpu_load: CpuLoad,
    last_sample_at: Instant,
    memory_percent: f64,
    light_taskbar: bool,
    canvas: Option<MeterCanvas>,
    shown_frame: Option<Frame>,
    shown_tooltip: String,
    tray: TrayIcon,
    previous_times: Option<CpuTimes>,
    history: VecDeque<CpuLoad>,
    popup: Option<HistoryPopup>,
    /// The meters on the second taskbars, while "Show on all screens" is on.
    overlays: Option<Overlays>,
    _display_watch: Option<DisplayWatch>,
}

impl App {
    fn new(hwnd: HWND) -> Self {
        let smoothing_seconds = settings::smoothing_seconds();
        let mut app = Self {
            smoothing_seconds,
            cpu: new_cpu_usage(smoothing_seconds),
            cpu_load: CpuLoad::default(),
            last_sample_at: Instant::now(),
            memory_percent: system::memory_used_percent().unwrap_or(0.0),
            light_taskbar: system::taskbar_uses_light_theme(),
            canvas: None,
            shown_frame: None,
            shown_tooltip: String::new(),
            tray: TrayIcon::new(hwnd, TRAY_CALLBACK),
            previous_times: None,
            history: VecDeque::with_capacity(HISTORY_SECONDS),
            popup: HistoryPopup::create(history_window_proc),
            overlays: if settings::shows_on_all_screens() { create_overlays() } else { None },
            _display_watch: DisplayWatch::register(hwnd),
        };
        if let Some(times) = system::cpu_times() {
            app.restart_window(times);
        }
        app.show(APP_NAME.to_owned());
        app.show_overlays();
        app
    }

    fn sample(&mut self) {
        self.apply_sent_messages();
        if let Some(times) = system::cpu_times() {
            if self.samples_stopped_for_a_while() {
                self.restart_window(times);
            } else {
                self.cpu_load = self.cpu.update(times);
                self.record_second(times);
            }
        }
        if let Some(memory_percent) = system::memory_used_percent() {
            self.memory_percent = memory_percent;
        }
        self.show(tooltip_text(self.cpu_load, self.memory_percent));
        self.show_overlays();
        self.refresh_popup();
    }

    /// Adds the load of the last sample interval to the history of the popup chart.
    fn record_second(&mut self, times: CpuTimes) {
        if let Some(load) = self.previous_times.and_then(|previous| compute(previous, times)) {
            if self.history.len() == HISTORY_SECONDS {
                self.history.pop_front();
            }
            self.history.push_back(load);
        }
        self.previous_times = Some(times);
    }

    fn refresh_popup(&self) {
        if let Some(popup) = &self.popup {
            popup.refresh();
        }
    }

    /// Opens the popup next to `anchor`, the tray icon or an overlay, or closes it when it is open.
    fn toggle_history(&self, anchor: RECT, dpi: u32) {
        let Some(popup) = &self.popup else {
            return;
        };
        if popup.is_visible() {
            popup.hide();
            return;
        }
        if POPUP_CLOSED_AT.get().is_some_and(|closed_at| closed_at.elapsed() < CLICK_AFTER_CLOSE) {
            return;
        }
        popup.show_near(anchor, dpi);
    }

    fn tray_anchor(&self) -> (RECT, u32) {
        (self.tray.icon_rect().unwrap_or_else(cursor_rect), system::taskbar_dpi())
    }

    fn show_overlays(&mut self) {
        if let Some(overlays) = &mut self.overlays {
            overlays.show(self.cpu_load, self.light_taskbar, &self.shown_tooltip);
        }
    }

    /// Turns the meters on the second taskbars on or off, and stores the choice.
    fn toggle_overlays(&mut self) {
        self.overlays = match self.overlays.take() {
            Some(_) => None,
            None => create_overlays(),
        };
        settings::save_shows_on_all_screens(self.overlays.is_some());
        self.show_overlays();
    }

    fn hide_history(&self) {
        if let Some(popup) = &self.popup {
            popup.hide();
        }
    }

    fn history_view(&self) -> HistoryView<'_> {
        HistoryView {
            loads: &self.history,
            cpu_load: self.cpu_load,
            memory_percent: self.memory_percent,
            smoothing_seconds: self.smoothing_seconds,
            light: self.light_taskbar,
        }
    }

    fn apply_sent_messages(&mut self) {
        if THEME_CHANGED.take() {
            self.light_taskbar = system::taskbar_uses_light_theme();
        }
        if TASKBAR_RESTARTED.take() {
            self.tray.add();
        }
    }

    fn samples_stopped_for_a_while(&mut self) -> bool {
        let now = Instant::now();
        let stopped = now.duration_since(self.last_sample_at) > MAX_SAMPLE_GAP;
        self.last_sample_at = now;
        stopped
    }

    /// Starts a new window and a new chart history at `times`. The shown value stays until the next sample.
    fn restart_window(&mut self, times: CpuTimes) {
        self.cpu = new_cpu_usage(self.smoothing_seconds);
        self.cpu.update(times);
        self.history.clear();
        self.previous_times = Some(times);
    }

    /// Shows the value of the new window at once, and stores the window for the next start.
    fn set_smoothing(&mut self, seconds: u32) {
        self.smoothing_seconds = seconds;
        self.cpu_load = self.cpu.set_window(window_samples(seconds));
        settings::save_smoothing_seconds(seconds);
        self.show(tooltip_text(self.cpu_load, self.memory_percent));
        self.show_overlays();
        self.refresh_popup();
    }

    /// Sends the meter and the tooltip to the shell, but only when one of them changed.
    fn show(&mut self, tooltip: String) {
        let frame = Frame::new(system::tray_icon_size(), self.cpu_load, self.light_taskbar);
        let new_icon = if self.shown_frame == Some(frame) { None } else { self.draw(frame) };
        if new_icon.is_none() && tooltip == self.shown_tooltip {
            return;
        }
        self.tray.update(new_icon, &tooltip);
        if new_icon.is_some() {
            self.shown_frame = Some(frame);
        }
        self.shown_tooltip = tooltip;
    }

    fn draw(&mut self, frame: Frame) -> Option<HICON> {
        if self.canvas.as_ref().is_none_or(|canvas| canvas.size() != frame.size) {
            self.canvas = MeterCanvas::new(frame.size);
        }
        self.canvas.as_mut()?.draw(frame)
    }
}

/// For example "CPU 25% (system 6%, user 19%)" and "Memory 95%". System means kernel-mode time.
/// The rounded parts always add up to the rounded total.
fn tooltip_text(cpu_load: CpuLoad, memory_percent: f64) -> String {
    let total = whole_percent(cpu_load.total());
    let user = whole_percent(cpu_load.user).min(total);
    format!(
        "CPU {total}% (system {}%, user {user}%)\nMemory {}%",
        total - user,
        whole_percent(memory_percent)
    )
}

fn whole_percent(percent: f64) -> u32 {
    percent.round().clamp(0.0, 100.0) as u32
}

fn window_samples(smoothing_seconds: u32) -> usize {
    (smoothing_seconds * 1000 / SAMPLE_INTERVAL_MS) as usize
}

/// Keeps the samples of the longest choice, so that a change to any choice shows at once.
fn new_cpu_usage(smoothing_seconds: u32) -> CpuUsage {
    CpuUsage::new(window_samples(smoothing_seconds), window_samples(LONGEST_SMOOTHING_SECONDS))
}

/// Runs `action` on the app and returns its result. Skips it when the app does not exist yet,
/// or when a message arrives while another handler uses the app.
fn with_app<R>(action: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|cell| {
        let mut app = cell.try_borrow_mut().ok()?;
        Some(action(app.as_mut()?))
    })
}

pub extern "system" fn window_proc(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_TIMER if wparam == TIMER_ID => {
            with_app(App::sample);
        }
        TRAY_CALLBACK => on_meter_mouse(lparam as u32 & 0xFFFF, |app| Some(app.tray_anchor())),
        WM_COMMAND => run_command(hwnd, wparam & 0xFFFF),
        WM_SETTINGCHANGE => THEME_CHANGED.set(true),
        WM_POWERBROADCAST => {
            match power::display_state(wparam, lparam) {
                Some(DisplayState::Off) => stop_timer(hwnd),
                Some(DisplayState::On) => start_timer(hwnd),
                None => {}
            }
            return 1;
        }
        WM_DESTROY => stop(),
        _ if is_taskbar_created(message) => TASKBAR_RESTARTED.set(true),
        _ => return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
    0
}

fn is_taskbar_created(message: u32) -> bool {
    let taskbar_created = TASKBAR_CREATED.load(Ordering::Relaxed);
    taskbar_created != 0 && message == taskbar_created
}

/// The mouse on the tray icon or on an overlay. `anchor` gives the rectangle and the DPI that the
/// history popup opens next to.
fn on_meter_mouse(mouse_message: u32, anchor: impl Fn(&App) -> Option<(RECT, u32)>) {
    let hwnd = MAIN_WINDOW.get();
    match mouse_message {
        WM_MOUSEMOVE => start_timer(hwnd),
        WM_LBUTTONUP => {
            if !IGNORE_NEXT_CLICK.take() {
                with_app(|app| {
                    if let Some((rect, dpi)) = anchor(app) {
                        app.toggle_history(rect, dpi);
                    }
                });
            }
        }
        WM_LBUTTONDBLCLK => {
            IGNORE_NEXT_CLICK.set(true);
            with_app(|app| app.hide_history());
            open_task_manager();
        }
        WM_RBUTTONUP => show_menu(hwnd),
        _ => {}
    }
}

fn create_overlays() -> Option<Overlays> {
    Overlays::create(overlay_window_proc, taskbar_event)
}

/// The messages of the meters on the second taskbars. A click does what a click on the tray icon does.
extern "system" fn overlay_window_proc(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_LBUTTONUP | WM_LBUTTONDBLCLK | WM_RBUTTONUP => {
            on_meter_mouse(message, |app| app.overlays.as_ref()?.anchor(hwnd));
        }
        // A close request, for example from taskkill, closes the app, not only the overlay.
        WM_CLOSE => unsafe {
            PostMessageW(MAIN_WINDOW.get(), WM_CLOSE, 0, 0);
        },
        _ => return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
    0
}

/// The hook events of the second taskbars: a taskbar moved, or an Explorer window came to the
/// foreground, which can raise a taskbar above its overlay.
extern "system" fn taskbar_event(_hook: HWINEVENTHOOK, event: u32, hwnd: HWND, object: i32, child: i32, _: u32, _: u32) {
    with_app(|app| {
        let Some(overlays) = &mut app.overlays else {
            return;
        };
        if event == EVENT_SYSTEM_FOREGROUND {
            overlays.keep_above_taskbars();
        } else if object == OBJID_WINDOW && child == CHILDID_SELF {
            overlays.follow(hwnd);
        }
    });
}

/// The messages of the history popup. It closes when it loses the focus or on Escape.
extern "system" fn history_window_proc(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_PAINT => paint_history(hwnd),
        WM_ACTIVATE if wparam & 0xFFFF == WA_INACTIVE => close_history(hwnd),
        WM_KEYDOWN if wparam == VK_ESCAPE => close_history(hwnd),
        // A close request, for example from taskkill, closes the app, not only the popup.
        WM_CLOSE => unsafe {
            PostMessageW(MAIN_WINDOW.get(), WM_CLOSE, 0, 0);
        },
        _ => return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
    0
}

fn paint_history(hwnd: HWND) {
    let mut paint: PAINTSTRUCT = unsafe { zeroed() };
    let hdc = unsafe { BeginPaint(hwnd, &mut paint) };
    with_app(|app| history_popup::draw(hwnd, hdc, &app.history_view()));
    unsafe { EndPaint(hwnd, &paint) };
}

fn close_history(hwnd: HWND) {
    unsafe { ShowWindow(hwnd, SW_HIDE) };
    POPUP_CLOSED_AT.set(Some(Instant::now()));
}

/// A small rectangle at the cursor, for when Windows does not give the rectangle of the tray icon.
fn cursor_rect() -> RECT {
    let mut cursor = POINT::default();
    unsafe { GetCursorPos(&mut cursor) };
    RECT { left: cursor.x, top: cursor.y, right: cursor.x + 1, bottom: cursor.y + 1 }
}

/// Runs a menu command. The menu sends it to the window as `WM_COMMAND`.
fn run_command(hwnd: HWND, command: usize) {
    match command {
        CMD_OPEN_TASK_MANAGER => open_task_manager(),
        CMD_START_WITH_WINDOWS => toggle_autostart(),
        CMD_SHOW_ON_ALL_SCREENS => {
            with_app(App::toggle_overlays);
        }
        CMD_ABOUT => show_about(hwnd),
        CMD_EXIT => unsafe {
            DestroyWindow(hwnd);
        },
        _ => {
            if let Some(seconds) = smoothing_choice(command) {
                with_app(|app| app.set_smoothing(seconds));
            }
        }
    }
}

fn smoothing_command(seconds: u32) -> usize {
    CMD_SMOOTHING_BASE + seconds as usize
}

fn smoothing_choice(command: usize) -> Option<u32> {
    SMOOTHING_CHOICES
        .into_iter()
        .find(|&seconds| smoothing_command(seconds) == command)
}

fn toggle_autostart() {
    if let Some(autostart) = Autostart::for_this_exe() {
        autostart.set_enabled(!autostart.is_enabled());
    }
}

/// Shows the menu at the cursor. The chosen item arrives later as `WM_COMMAND`.
fn show_menu(hwnd: HWND) {
    let starts_with_windows = Autostart::for_this_exe().is_some_and(|autostart| autostart.is_enabled());
    let Some((smoothing_seconds, on_all_screens)) = with_app(|app| (app.smoothing_seconds, app.overlays.is_some())) else {
        return;
    };
    let Some(smoothing_menu) = smoothing_menu(smoothing_seconds) else {
        return;
    };
    let menu = unsafe { CreatePopupMenu() };
    if menu.is_null() {
        unsafe { DestroyMenu(smoothing_menu) };
        return;
    }
    let checked_if = |on: bool| if on { MF_STRING | MF_CHECKED } else { MF_STRING };
    append_item(menu, MF_STRING, CMD_OPEN_TASK_MANAGER, "Open Task Manager");
    append_item(menu, MF_POPUP, smoothing_menu as usize, "Smoothing");
    append_item(menu, checked_if(on_all_screens), CMD_SHOW_ON_ALL_SCREENS, "Show on all screens");
    append_item(menu, checked_if(starts_with_windows), CMD_START_WITH_WINDOWS, "Start with Windows");
    append_item(menu, MF_SEPARATOR, 0, "");
    append_item(menu, MF_STRING, CMD_ABOUT, "About PerfTray");
    append_item(menu, MF_STRING, CMD_EXIT, "Exit");
    let mut cursor = POINT::default();
    unsafe {
        GetCursorPos(&mut cursor);
        // Without the foreground window, the menu does not close when the user clicks elsewhere.
        SetForegroundWindow(hwnd);
        TrackPopupMenu(menu, TPM_RIGHTBUTTON, cursor.x, cursor.y, 0, hwnd, null());
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);
    }
}

/// The submenu with one radio item for each smoothing choice. The main menu destroys it.
fn smoothing_menu(current_seconds: u32) -> Option<HMENU> {
    let menu = unsafe { CreatePopupMenu() };
    if menu.is_null() {
        return None;
    }
    for seconds in SMOOTHING_CHOICES {
        append_item(menu, MF_STRING, smoothing_command(seconds), &format!("{seconds} seconds"));
    }
    let first = smoothing_command(SMOOTHING_CHOICES[0]) as u32;
    let last = smoothing_command(SMOOTHING_CHOICES[SMOOTHING_CHOICES.len() - 1]) as u32;
    let current = smoothing_command(current_seconds) as u32;
    unsafe { CheckMenuRadioItem(menu, first, last, current, MF_BYCOMMAND) };
    Some(menu)
}

fn show_about(hwnd: HWND) {
    let text = format!(
        "{APP_NAME} {}\n\n{}\n\nAuthor: {}",
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_DESCRIPTION"),
        env!("CARGO_PKG_AUTHORS").replace(':', ", ")
    );
    let (text, caption) = (wide(&text), wide(&format!("About {APP_NAME}")));
    unsafe { MessageBoxW(hwnd, text.as_ptr(), caption.as_ptr(), MB_OK | MB_ICONINFORMATION | MB_SETFOREGROUND) };
}

fn append_item(menu: HMENU, flags: u32, id: usize, text: &str) {
    let text = wide(text);
    let text = if flags & MF_SEPARATOR != 0 { null() } else { text.as_ptr() };
    unsafe { AppendMenuW(menu, flags, id, text) };
}

fn open_task_manager() {
    let (operation, file) = (wide("open"), wide("taskmgr.exe"));
    unsafe { ShellExecuteW(null_mut(), operation.as_ptr(), file.as_ptr(), null(), null(), SW_SHOWNORMAL) };
}

/// Removes the tray icon and frees the drawing handles before the message loop ends.
fn stop() {
    let app = APP.with(|cell| cell.try_borrow_mut().ok().and_then(|mut app| app.take()));
    drop(app);
    unsafe { PostQuitMessage(0) };
}
