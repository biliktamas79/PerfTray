//! PerfTray: a notification area meter that shows the time-based CPU usage of Task Manager's
//! Details tab, as a stacked bar of kernel time and user time.

#![windows_subsystem = "windows"]

mod app;
mod autostart;
mod history_popup;
mod meter_icon;
mod meter_pixels;
mod overlay;
mod power;
mod registry;
mod settings;
mod system;
mod tray;
mod win32;

use core::mem::{size_of, zeroed};
use core::ptr::{null, null_mut};

use win32::*;

const SINGLE_INSTANCE_MUTEX: &str = r"Local\PerfTray.SingleInstance.6b0f3c1e";
const WINDOW_CLASS: &str = "PerfTray.HiddenWindow";

fn main() {
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    power::prefer_efficiency();
    if !acquire_single_instance() {
        return;
    }
    let Some(hwnd) = create_hidden_window() else {
        return;
    };
    app::start(hwnd);
    run_message_loop();
}

/// Holds a named mutex until the process ends. Returns false when another instance holds it.
fn acquire_single_instance() -> bool {
    let name = wide(SINGLE_INSTANCE_MUTEX);
    let mutex = unsafe { CreateMutexW(null(), 0, name.as_ptr()) };
    let already_exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    !mutex.is_null() && !already_exists
}

/// A top-level window that is never shown. It receives the tray, timer, theme and power messages.
/// A message-only window would not receive the broadcast messages.
fn create_hidden_window() -> Option<HWND> {
    let class_name = wide(WINDOW_CLASS);
    let title = wide("PerfTray");
    unsafe {
        let instance = GetModuleHandleW(null());
        let class = WNDCLASSEXW {
            size: size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            window_proc: app::window_proc,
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
            WS_EX_TOOLWINDOW,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        (!hwnd.is_null()).then_some(hwnd)
    }
}

fn run_message_loop() {
    let mut message: MSG = unsafe { zeroed() };
    while unsafe { GetMessageW(&mut message, null_mut(), 0, 0) } > 0 {
        unsafe {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}
