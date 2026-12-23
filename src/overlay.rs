//! The meter on the second taskbars. Windows shows notification area icons on the main taskbar
//! only, so PerfTray puts a small window on each other taskbar, at the left end or at the offset
//! that the user set. The window follows its taskbar when the taskbar moves or hides, and stays
//! above it. It has the tooltip, the menu and the clicks of the tray icon.

use core::mem::size_of;
use core::ptr::{null, null_mut};

use perftray::cpu_usage::CpuLoad;
use perftray::overlay_layout::{Bounds, overlay_bounds};

use crate::meter_icon::{Frame, MeterCanvas};
use crate::settings;
use crate::system;
use crate::win32::*;

const CLASS_NAME: &str = "PerfTray.Overlay";
const SECONDARY_TASKBAR_CLASS: &str = "Shell_SecondaryTrayWnd";
const TOOLTIP_CLASS: &str = "tooltips_class32";
/// Any maximum width makes the tooltip break its lines at `\n`. This one is wider than the text.
const TOOLTIP_MAX_WIDTH: isize = 1000;

/// One overlay for each second taskbar, and the hooks that report when a taskbar moves.
pub struct Overlays {
    taskbar_class: Vec<u16>,
    /// The offset of the meter from a taskbar end, in pixels at 96 DPI. None while the meters must
    /// hide: with left-aligned icons, the Start button is at the left end, so a meter there would
    /// cover it. The hidden "Start" child window of a taskbar cannot tell, because Explorer moves
    /// it to the left end while the taskbar slides. `show` reads both settings at each sample,
    /// because a change in Settings sends no `WM_SETTINGCHANGE` to PerfTray.
    offset: Option<i32>,
    event_proc: WINEVENTPROC,
    /// The text of the tray tooltip, which the overlays show too.
    tooltip_text: String,
    /// Before `windows`, so that the tooltip goes before the windows that it watches.
    tooltip: Option<Tooltip>,
    windows: Vec<Overlay>,
    hooks: Vec<WinEventHook>,
}

impl Overlays {
    /// `window_proc` handles the messages of the overlay windows, and `event_proc` the hook events.
    pub fn create(window_proc: WNDPROC, event_proc: WINEVENTPROC) -> Option<Self> {
        if !register_class(window_proc) {
            return None;
        }
        let mut overlays = Self {
            taskbar_class: wide(SECONDARY_TASKBAR_CLASS),
            offset: None,
            event_proc,
            tooltip_text: String::new(),
            tooltip: None,
            windows: Vec::new(),
            hooks: Vec::new(),
        };
        overlays.rebuild();
        Some(overlays)
    }

    /// Draws the load, sets the tooltip, places each overlay and keeps it above its taskbar. Makes
    /// the overlays again when a taskbar came or went, for example after a display change or an
    /// Explorer restart.
    pub fn show(&mut self, load: CpuLoad, light_taskbar: bool, tooltip_text: &str) {
        let offset = settings::overlay_offset();
        self.offset = (offset < 0 || !system::taskbar_left_aligned()).then_some(offset);
        if self.taskbars_changed() {
            self.rebuild();
        }
        self.set_tooltip_text(tooltip_text);
        for overlay in &mut self.windows {
            overlay.draw(load, light_taskbar);
            overlay.place(self.offset);
            overlay.keep_above_taskbar();
        }
    }

    /// Places the overlay of `taskbar` again, after the taskbar moved.
    pub fn follow(&mut self, taskbar: HWND) {
        if let Some(overlay) = self.windows.iter_mut().find(|overlay| overlay.taskbar == taskbar) {
            overlay.place(self.offset);
        }
    }

    pub fn keep_above_taskbars(&self) {
        for overlay in &self.windows {
            overlay.keep_above_taskbar();
        }
    }

    /// The screen rectangle and the DPI of the overlay window `hwnd`, for the history popup.
    pub fn anchor(&self, hwnd: HWND) -> Option<(RECT, u32)> {
        let overlay = self.windows.iter().find(|overlay| overlay.hwnd == hwnd)?;
        let mut rect = RECT::default();
        let read = unsafe { GetWindowRect(overlay.hwnd, &mut rect) } != 0;
        read.then(|| (rect, unsafe { GetDpiForWindow(overlay.hwnd) }))
    }

    /// Compares the second taskbars with the overlays as a set, because their order changes with the z-order.
    fn taskbars_changed(&self) -> bool {
        let mut count = 0;
        let mut taskbar = self.next_taskbar(null_mut());
        while !taskbar.is_null() {
            if !self.windows.iter().any(|overlay| overlay.taskbar == taskbar) {
                return true;
            }
            count += 1;
            taskbar = self.next_taskbar(taskbar);
        }
        count != self.windows.len()
    }

    /// Sends the text to the tooltip, but only when it changed.
    fn set_tooltip_text(&mut self, text: &str) {
        if text == self.tooltip_text {
            return;
        }
        self.tooltip_text.clear();
        self.tooltip_text.push_str(text);
        if let Some(tooltip) = &self.tooltip {
            let mut text = wide(text);
            for overlay in &self.windows {
                tooltip.send(TTM_UPDATETIPTEXTW, overlay.hwnd, &mut text);
            }
        }
    }

    /// Makes one overlay for each second taskbar, one tooltip tool for each overlay, and the hooks.
    fn rebuild(&mut self) {
        self.tooltip = None;
        self.hooks.clear();
        self.windows.clear();
        let mut taskbar = self.next_taskbar(null_mut());
        while !taskbar.is_null() {
            self.windows.extend(Overlay::create(taskbar));
            taskbar = self.next_taskbar(taskbar);
        }
        if !self.windows.is_empty() {
            self.tooltip = Tooltip::create();
        }
        if let Some(tooltip) = &self.tooltip {
            let mut text = wide(&self.tooltip_text);
            for overlay in &self.windows {
                tooltip.send(TTM_ADDTOOLW, overlay.hwnd, &mut text);
            }
        }
        self.hook_taskbars();
    }

    /// A hook for the moves on each taskbar thread, and a hook for the foreground changes of each
    /// Explorer process, because a click on a taskbar raises it above its overlay.
    fn hook_taskbars(&mut self) {
        for overlay in &self.windows {
            let mut process = 0;
            let thread = unsafe { GetWindowThreadProcessId(overlay.taskbar, &mut process) };
            if thread == 0 {
                continue;
            }
            if !self.hooks.iter().any(|hook| hook.thread == thread) {
                self.hooks.extend(WinEventHook::set(EVENT_OBJECT_LOCATIONCHANGE, process, thread, self.event_proc));
            }
            if !self.hooks.iter().any(|hook| hook.process == process && hook.thread == 0) {
                self.hooks.extend(WinEventHook::set(EVENT_SYSTEM_FOREGROUND, process, 0, self.event_proc));
            }
        }
    }

    fn next_taskbar(&self, after: HWND) -> HWND {
        unsafe { FindWindowExW(null_mut(), after, self.taskbar_class.as_ptr(), null()) }
    }
}

/// A layered window with the meter, on one second taskbar.
struct Overlay {
    hwnd: HWND,
    taskbar: HWND,
    canvas: Option<MeterCanvas>,
    shown_frame: Option<Frame>,
    /// Where the window is, or None while it is hidden.
    shown_at: Option<Bounds>,
}

impl Overlay {
    fn create(taskbar: HWND) -> Option<Self> {
        let (class_name, title) = (wide(CLASS_NAME), wide("PerfTray meter"));
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            )
        };
        (!hwnd.is_null()).then_some(Self {
            hwnd,
            taskbar,
            canvas: None,
            shown_frame: None,
            shown_at: None,
        })
    }

    /// Paints the meter at the small icon size of the taskbar's DPI, but only when the frame changed.
    fn draw(&mut self, load: CpuLoad, light_taskbar: bool) {
        let size = system::small_icon_size(unsafe { GetDpiForWindow(self.taskbar) });
        let frame = Frame::new(size, load, light_taskbar);
        if self.shown_frame == Some(frame) {
            return;
        }
        if self.canvas.as_ref().is_none_or(|canvas| canvas.size() != size) {
            self.canvas = MeterCanvas::new(size);
        }
        let Some(canvas) = &mut self.canvas else {
            return;
        };
        canvas.paint(frame);
        if update_layered_window(self.hwnd, canvas) {
            self.shown_frame = Some(frame);
        }
    }

    /// Moves, shows or hides the window, but only when its place changed. `offset` is in pixels at
    /// 96 DPI, and None hides the window.
    fn place(&mut self, offset: Option<i32>) {
        let target = offset.and_then(|offset| self.target(offset));
        if target == self.shown_at {
            return;
        }
        unsafe {
            match target {
                Some(slot) => SetWindowPos(
                    self.hwnd,
                    HWND_TOPMOST,
                    slot.left,
                    slot.top,
                    slot.right - slot.left,
                    slot.bottom - slot.top,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                ),
                None => ShowWindow(self.hwnd, SW_HIDE),
            };
        }
        self.shown_at = target;
    }

    /// Where the window must be now. None before the first paint, while the taskbar is hidden, and
    /// while it is not topmost, because then a full-screen window covers it.
    fn target(&self, offset: i32) -> Option<Bounds> {
        let size = self.shown_frame?.size;
        let topmost = (unsafe { GetWindowLongPtrW(self.taskbar, GWL_EXSTYLE) } as u32 & WS_EX_TOPMOST) != 0;
        if !topmost || unsafe { IsWindowVisible(self.taskbar) } == 0 {
            return None;
        }
        let offset = offset.saturating_mul(unsafe { GetDpiForWindow(self.taskbar) } as i32) / 96;
        overlay_bounds(window_bounds(self.taskbar)?, monitor_bounds(self.taskbar)?, size, offset)
    }

    /// Raises the window when Explorer raised the taskbar above it.
    fn keep_above_taskbar(&self) {
        if self.shown_at.is_some() && !self.is_above_taskbar() {
            unsafe { SetWindowPos(self.hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
        }
    }

    /// Walks up the z-order from the taskbar. Only topmost windows are above it, so the walk is short.
    fn is_above_taskbar(&self) -> bool {
        let mut window = unsafe { GetWindow(self.taskbar, GW_HWNDPREV) };
        while !window.is_null() {
            if window == self.hwnd {
                return true;
            }
            window = unsafe { GetWindow(window, GW_HWNDPREV) };
        }
        false
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        unsafe { DestroyWindow(self.hwnd) };
    }
}

/// An out-of-context WinEvent hook. Windows posts its events to the message queue of this thread.
struct WinEventHook {
    handle: HWINEVENTHOOK,
    process: u32,
    thread: u32,
}

impl WinEventHook {
    fn set(event: u32, process: u32, thread: u32, callback: WINEVENTPROC) -> Option<Self> {
        let flags = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
        let handle = unsafe { SetWinEventHook(event, event, null_mut(), callback, process, thread, flags) };
        (!handle.is_null()).then_some(Self { handle, process, thread })
    }
}

impl Drop for WinEventHook {
    fn drop(&mut self) {
        unsafe { UnhookWinEvent(self.handle) };
    }
}

/// A Common Controls tooltip with one tool for each overlay window. The tools watch the mouse on
/// their windows, so the text shows after the usual hover time, as on the tray icon.
struct Tooltip {
    hwnd: HWND,
}

impl Tooltip {
    /// `TTS_ALWAYSTIP` shows the text although PerfTray is not the foreground app.
    fn create() -> Option<Self> {
        let class_name = wide(TOOLTIP_CLASS);
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOPMOST,
                class_name.as_ptr(),
                null(),
                WS_POPUP | TTS_ALWAYSTIP | TTS_NOPREFIX,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            )
        };
        if hwnd.is_null() {
            return None;
        }
        unsafe { SendMessageW(hwnd, TTM_SETMAXTIPWIDTH, 0, TOOLTIP_MAX_WIDTH) };
        Some(Self { hwnd })
    }

    /// Sends `TTM_ADDTOOLW` or `TTM_UPDATETIPTEXTW` for the tool of `window`. The tooltip keeps a
    /// copy of the text.
    fn send(&self, message: u32, window: HWND, text: &mut [u16]) {
        let info = TOOLINFOW {
            size: size_of::<TOOLINFOW>() as u32,
            flags: TTF_IDISHWND | TTF_SUBCLASS,
            hwnd: window,
            id: window as usize,
            rect: RECT::default(),
            instance: null_mut(),
            text: text.as_mut_ptr(),
            lparam: 0,
            reserved: null_mut(),
        };
        unsafe { SendMessageW(self.hwnd, message, 0, (&raw const info) as LPARAM) };
    }
}

impl Drop for Tooltip {
    fn drop(&mut self) {
        unsafe { DestroyWindow(self.hwnd) };
    }
}

/// Registers the window class once. A second registration, after the user turned the overlays
/// off and on again, finds the class already there.
fn register_class(window_proc: WNDPROC) -> bool {
    let class_name = wide(CLASS_NAME);
    let class = WNDCLASSEXW {
        size: size_of::<WNDCLASSEXW>() as u32,
        style: CS_DBLCLKS,
        window_proc,
        class_extra: 0,
        window_extra: 0,
        instance: unsafe { GetModuleHandleW(null()) },
        icon: null_mut(),
        cursor: null_mut(),
        background: null_mut(),
        menu_name: null(),
        class_name: class_name.as_ptr(),
        small_icon: null_mut(),
    };
    unsafe { RegisterClassExW(&class) != 0 || GetLastError() == ERROR_CLASS_ALREADY_EXISTS }
}

/// Gives the bitmap of `canvas` to the layered window, which keeps its own copy. Frees the memory
/// DC before it returns.
fn update_layered_window(hwnd: HWND, canvas: &MeterCanvas) -> bool {
    let size = SIZE { cx: canvas.size(), cy: canvas.size() };
    let origin = POINT::default();
    let blend = BLENDFUNCTION {
        blend_op: AC_SRC_OVER,
        blend_flags: 0,
        source_constant_alpha: 255,
        alpha_format: AC_SRC_ALPHA,
    };
    unsafe {
        let dc = CreateCompatibleDC(null_mut());
        if dc.is_null() {
            return false;
        }
        let old_bitmap = SelectObject(dc, canvas.bitmap());
        let updated = UpdateLayeredWindow(hwnd, null_mut(), null(), &size, dc, &origin, 0, &blend, ULW_ALPHA) != 0;
        SelectObject(dc, old_bitmap);
        DeleteDC(dc);
        updated
    }
}

fn window_bounds(hwnd: HWND) -> Option<Bounds> {
    let mut rect = RECT::default();
    let read = !hwnd.is_null() && unsafe { GetWindowRect(hwnd, &mut rect) } != 0;
    read.then(|| bounds(rect))
}

fn monitor_bounds(hwnd: HWND) -> Option<Bounds> {
    let mut info = MONITORINFO {
        size: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let read = unsafe { GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info) } != 0;
    read.then(|| bounds(info.monitor))
}

fn bounds(rect: RECT) -> Bounds {
    Bounds {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    }
}
