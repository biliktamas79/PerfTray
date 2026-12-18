//! Reads what PerfTray shows from Windows: processor times, memory, the taskbar theme and the
//! tray icon size.

use core::mem::size_of;
use core::ptr::{null, null_mut};

use perftray::cpu_usage::CpuTimes;

use crate::registry;
use crate::win32::*;

const PERSONALIZE_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const FALLBACK_ICON_SIZE: i32 = 16;
const LONG_PATH_CHARS: usize = 32_768;

pub fn cpu_times() -> Option<CpuTimes> {
    let (mut idle, mut kernel, mut user) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
    let read = unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } != 0;
    read.then(|| CpuTimes {
        idle: idle.ticks(),
        kernel: kernel.ticks(),
        user: user.ticks(),
    })
}

pub fn memory_used_percent() -> Option<f64> {
    let mut status = MEMORYSTATUSEX {
        length: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    let read = unsafe { GlobalMemoryStatusEx(&mut status) } != 0;
    (read && status.total_phys > 0).then(|| {
        let used = status.total_phys.saturating_sub(status.avail_phys);
        100.0 * used as f64 / status.total_phys as f64
    })
}

pub fn taskbar_uses_light_theme() -> bool {
    registry::read_dword(HKEY_CURRENT_USER, PERSONALIZE_KEY, "SystemUsesLightTheme") == Some(1)
}

/// The small icon size at the DPI of the taskbar, so that the shell does not scale the icon.
pub fn tray_icon_size() -> i32 {
    let size = unsafe { GetSystemMetricsForDpi(SM_CXSMICON, taskbar_dpi()) };
    if size > 0 { size } else { FALLBACK_ICON_SIZE }
}

pub fn taskbar_dpi() -> u32 {
    let taskbar_class = wide("Shell_TrayWnd");
    let taskbar = unsafe { FindWindowW(taskbar_class.as_ptr(), null()) };
    let dpi = if taskbar.is_null() { 0 } else { unsafe { GetDpiForWindow(taskbar) } };
    if dpi > 0 { dpi } else { unsafe { GetDpiForSystem() } }
}

pub fn exe_path() -> Option<String> {
    let mut buffer = vec![0u16; LONG_PATH_CHARS];
    let length = unsafe { GetModuleFileNameW(null_mut(), buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
    (length > 0 && length < buffer.len()).then(|| String::from_utf16_lossy(&buffer[..length]))
}
