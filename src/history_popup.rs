//! The history popup: a small window near the tray icon with a stacked area chart of the
//! 1-second CPU loads of the last minute. System time is at the bottom, user time on top.

use core::mem::size_of;
use core::ptr::{null, null_mut};
use std::collections::VecDeque;

use perftray::cpu_usage::CpuLoad;

use crate::win32::*;

pub const HISTORY_SECONDS: usize = 60;
const CLASS_NAME: &str = "PerfTray.History";
const WIDTH: i32 = 340;
const HEIGHT: i32 = 190;
const MARGIN: i32 = 12;

/// Colors as 0xRRGGBB. The series colors are the pairs that the tray icon uses. The dataviz
/// palette validator passed them on #f3f3f3 and #202020, which are the surfaces here.
struct Palette {
    surface: u32,
    border: u32,
    grid: u32,
    text: u32,
    secondary: u32,
    kernel: u32,
    user: u32,
}

const LIGHT: Palette = Palette {
    surface: 0xF3F3F3,
    border: 0xC8C8C8,
    grid: 0xDCDCDC,
    text: 0x191919,
    secondary: 0x666666,
    kernel: 0xCC5A1C,
    user: 0x257DE0,
};

const DARK: Palette = Palette {
    surface: 0x202020,
    border: 0x454545,
    grid: 0x383838,
    text: 0xEFEFEF,
    secondary: 0x9C9C9C,
    kernel: 0xE76624,
    user: 0x338CED,
};

/// What the popup shows.
pub struct HistoryView<'a> {
    pub loads: &'a VecDeque<CpuLoad>,
    pub cpu_load: CpuLoad,
    pub memory_percent: f64,
    pub smoothing_seconds: u32,
    pub light: bool,
}

pub struct HistoryPopup {
    hwnd: HWND,
}

impl HistoryPopup {
    /// Makes the hidden popup window. `window_proc` handles its messages.
    pub fn create(window_proc: WNDPROC) -> Option<Self> {
        let class_name = wide(CLASS_NAME);
        let title = wide("PerfTray history");
        unsafe {
            let instance = GetModuleHandleW(null());
            let class = WNDCLASSEXW {
                size: size_of::<WNDCLASSEXW>() as u32,
                style: CS_DROPSHADOW,
                window_proc,
                class_extra: 0,
                window_extra: 0,
                instance,
                icon: null_mut(),
                cursor: null_mut(),
                background: null_mut(),
                menu_name: null(),
                class_name: class_name.as_ptr(),
                small_icon: null_mut(),
            };
            if RegisterClassExW(&class) == 0 {
                return None;
            }
            let hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            (!hwnd.is_null()).then_some(Self { hwnd })
        }
    }

    pub fn is_visible(&self) -> bool {
        unsafe { IsWindowVisible(self.hwnd) != 0 }
    }

    pub fn hide(&self) {
        unsafe { ShowWindow(self.hwnd, SW_HIDE) };
    }

    /// Asks for a new paint when the popup is visible.
    pub fn refresh(&self) {
        if self.is_visible() {
            unsafe { InvalidateRect(self.hwnd, null(), 0) };
        }
    }

    /// Shows the popup next to `anchor`, the tray icon, inside the work area of its monitor.
    pub fn show_near(&self, anchor: RECT, dpi: u32) {
        let scale = |value: i32| value * dpi as i32 / 96;
        let (width, height, margin) = (scale(WIDTH), scale(HEIGHT), scale(MARGIN));
        let (x, y) = place(&anchor, &work_area(&anchor), width, height, margin);
        unsafe {
            SetWindowPos(self.hwnd, HWND_TOPMOST, x, y, width, height, SWP_SHOWWINDOW);
            SetForegroundWindow(self.hwnd);
        }
    }
}

impl Drop for HistoryPopup {
    fn drop(&mut self) {
        unsafe { DestroyWindow(self.hwnd) };
    }
}

fn work_area(anchor: &RECT) -> RECT {
    let mut info = MONITORINFO {
        size: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    unsafe { GetMonitorInfoW(MonitorFromRect(anchor, MONITOR_DEFAULTTONEAREST), &mut info) };
    info.work
}

/// Below a top taskbar, beside a side taskbar, and else above the anchor. Always inside the work area.
fn place(anchor: &RECT, work: &RECT, width: i32, height: i32, margin: i32) -> (i32, i32) {
    let centered_x = (anchor.left + anchor.right) / 2 - width / 2;
    let centered_y = (anchor.top + anchor.bottom) / 2 - height / 2;
    let (x, y) = if anchor.bottom <= work.top {
        (centered_x, work.top + margin)
    } else if anchor.left >= work.right {
        (work.right - width - margin, centered_y)
    } else if anchor.right <= work.left {
        (work.left + margin, centered_y)
    } else {
        (centered_x, anchor.top.min(work.bottom) - height - margin)
    };
    let x = x.clamp(work.left + margin, (work.right - width - margin).max(work.left + margin));
    let y = y.clamp(work.top + margin, (work.bottom - height - margin).max(work.top + margin));
    (x, y)
}

/// Paints the popup into `hdc`. Draws into a memory bitmap first, so that the popup does not flicker.
pub fn draw(hwnd: HWND, hdc: HDC, view: &HistoryView) {
    let mut client = RECT::default();
    unsafe { GetClientRect(hwnd, &mut client) };
    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);
    let scale = |value: i32| value * dpi as i32 / 96;
    let Some(canvas) = Canvas::new(hdc, client.right, client.bottom) else {
        return;
    };
    let palette = if view.light { &LIGHT } else { &DARK };
    let (title_font, body_font) = (Font::new(14, FW_SEMIBOLD, dpi), Font::new(9, FW_NORMAL, dpi));
    let (left, right) = (scale(MARGIN), client.right - scale(MARGIN));

    canvas.fill(client, palette.surface);
    canvas.frame(client, palette.border);

    let total = whole_percent(view.cpu_load.total());
    let user = whole_percent(view.cpu_load.user).min(total);
    let header = RECT { left, top: scale(8), right, bottom: scale(36) };
    canvas.text(&title_font, palette.text, header, &format!("CPU {total}%"), DT_LEFT);
    let memory = format!("Memory {}%", whole_percent(view.memory_percent));
    canvas.text(&body_font, palette.secondary, header, &memory, DT_RIGHT);

    let legend = RECT { left, top: scale(38), right, bottom: scale(56) };
    let mut x = left;
    for (color, label) in [(palette.kernel, format!("System {}%", total - user)), (palette.user, format!("User {user}%"))] {
        let swatch = scale(10);
        let top = (legend.top + legend.bottom - swatch) / 2;
        canvas.fill(RECT { left: x, top, right: x + swatch, bottom: top + swatch }, color);
        x += swatch + scale(6);
        canvas.text(&body_font, palette.text, RECT { left: x, ..legend }, &label, DT_LEFT);
        x += canvas.text_width(&body_font, &label) + scale(16);
    }
    let average = format!("{} s average", view.smoothing_seconds);
    canvas.text(&body_font, palette.secondary, legend, &average, DT_RIGHT);

    let chart = RECT { left, top: scale(62), right, bottom: client.bottom - scale(26) };
    draw_chart(&canvas, chart, palette, view.loads, scale(2));
    let top_label = RECT { left, top: chart.top + scale(2), right: right - scale(4), bottom: chart.top + scale(18) };
    canvas.text(&body_font, palette.secondary, top_label, "100%", DT_RIGHT);
    let footer = RECT { left, top: chart.bottom + scale(4), right, bottom: client.bottom - scale(4) };
    let span = format!("{HISTORY_SECONDS} seconds, one value a second");
    canvas.text(&body_font, palette.secondary, footer, &span, DT_LEFT);
    canvas.text(&body_font, palette.secondary, footer, "now", DT_RIGHT);
    canvas.present();
}

/// The grid, then the user area from the total line down to the kernel line, then the kernel
/// area down to the base line, with a gap in the surface color between the two areas.
fn draw_chart(canvas: &Canvas, chart: RECT, palette: &Palette, loads: &VecDeque<CpuLoad>, gap: i32) {
    let (width, height) = (chart.right - chart.left, chart.bottom - chart.top);
    for quarter in 1..4 {
        let y = chart.top + height * quarter / 4;
        canvas.polyline(palette.grid, 1, &[POINT { x: chart.left, y }, POINT { x: chart.right, y }]);
    }
    if loads.len() >= 2 {
        let first_slot = HISTORY_SECONDS.saturating_sub(loads.len());
        let x = |index: usize| chart.left + ((first_slot + index) as i32 * width) / (HISTORY_SECONDS as i32 - 1);
        let y = |percent: f64| chart.bottom - (percent.clamp(0.0, 100.0) / 100.0 * f64::from(height)).round() as i32;
        let line = |value: fn(&CpuLoad) -> f64| -> Vec<POINT> {
            loads.iter().enumerate().map(|(index, load)| POINT { x: x(index), y: y(value(load)) }).collect()
        };
        let kernel_line = line(|load| load.kernel);
        let total_line = line(|load| load.total());
        let base = [POINT { x: x(loads.len() - 1), y: chart.bottom }, POINT { x: x(0), y: chart.bottom }];
        let user_area: Vec<POINT> = total_line.iter().chain(kernel_line.iter().rev()).copied().collect();
        let kernel_area: Vec<POINT> = kernel_line.iter().chain(base.iter()).copied().collect();
        canvas.polygon(palette.user, &user_area);
        canvas.polygon(palette.kernel, &kernel_area);
        canvas.polyline(palette.surface, gap, &kernel_line);
    }
    canvas.frame(chart, palette.grid);
}

fn whole_percent(percent: f64) -> u32 {
    percent.round().clamp(0.0, 100.0) as u32
}

/// GDI wants 0x00BBGGRR.
fn color_ref(rgb: u32) -> u32 {
    ((rgb & 0xFF) << 16) | (rgb & 0xFF00) | ((rgb >> 16) & 0xFF)
}

struct Font(HGDIOBJ);

impl Font {
    fn new(points: i32, weight: i32, dpi: u32) -> Self {
        let face = wide("Segoe UI");
        let height = -(points * dpi as i32 / 72);
        Self(unsafe { CreateFontW(height, 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET, 0, 0, CLEARTYPE_QUALITY, 0, face.as_ptr()) })
    }
}

impl Drop for Font {
    fn drop(&mut self) {
        unsafe { DeleteObject(self.0) };
    }
}

/// A memory bitmap of the window size. Every GDI object that a method makes, it also deletes.
struct Canvas {
    target: HDC,
    dc: HDC,
    bitmap: HBITMAP,
    old_bitmap: HGDIOBJ,
    width: i32,
    height: i32,
}

impl Canvas {
    fn new(target: HDC, width: i32, height: i32) -> Option<Self> {
        unsafe {
            let dc = CreateCompatibleDC(target);
            if dc.is_null() {
                return None;
            }
            let bitmap = CreateCompatibleBitmap(target, width, height);
            if bitmap.is_null() {
                DeleteDC(dc);
                return None;
            }
            let old_bitmap = SelectObject(dc, bitmap);
            SetBkMode(dc, BK_TRANSPARENT);
            Some(Self { target, dc, bitmap, old_bitmap, width, height })
        }
    }

    fn fill(&self, rect: RECT, color: u32) {
        unsafe {
            let brush = CreateSolidBrush(color_ref(color));
            FillRect(self.dc, &rect, brush);
            DeleteObject(brush);
        }
    }

    fn frame(&self, rect: RECT, color: u32) {
        unsafe {
            let brush = CreateSolidBrush(color_ref(color));
            FrameRect(self.dc, &rect, brush);
            DeleteObject(brush);
        }
    }

    fn text(&self, font: &Font, color: u32, rect: RECT, text: &str, align: u32) {
        let text = wide(text);
        let mut rect = rect;
        unsafe {
            let old_font = SelectObject(self.dc, font.0);
            SetTextColor(self.dc, color_ref(color));
            DrawTextW(self.dc, text.as_ptr(), -1, &mut rect, align | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
            SelectObject(self.dc, old_font);
        }
    }

    fn text_width(&self, font: &Font, text: &str) -> i32 {
        let text = wide(text);
        let mut rect = RECT::default();
        unsafe {
            let old_font = SelectObject(self.dc, font.0);
            DrawTextW(self.dc, text.as_ptr(), -1, &mut rect, DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX);
            SelectObject(self.dc, old_font);
        }
        rect.right - rect.left
    }

    fn polyline(&self, color: u32, width: i32, points: &[POINT]) {
        unsafe {
            let pen = CreatePen(PS_SOLID, width, color_ref(color));
            let old_pen = SelectObject(self.dc, pen);
            Polyline(self.dc, points.as_ptr(), points.len() as i32);
            SelectObject(self.dc, old_pen);
            DeleteObject(pen);
        }
    }

    fn polygon(&self, color: u32, points: &[POINT]) {
        unsafe {
            let brush = CreateSolidBrush(color_ref(color));
            let old_brush = SelectObject(self.dc, brush);
            let old_pen = SelectObject(self.dc, GetStockObject(NULL_PEN));
            Polygon(self.dc, points.as_ptr(), points.len() as i32);
            SelectObject(self.dc, old_pen);
            SelectObject(self.dc, old_brush);
            DeleteObject(brush);
        }
    }

    fn present(&self) {
        unsafe { BitBlt(self.target, 0, 0, self.width, self.height, self.dc, 0, 0, SRCCOPY) };
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old_bitmap);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}
