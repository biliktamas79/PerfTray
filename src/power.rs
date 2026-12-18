//! Keeps PerfTray out of the way of idle and sleep. The process asks for EcoQoS, and it watches
//! the display state, so that it samples only while somebody can see the tray.
//! PerfTray makes no power requests, so it never keeps the system or the display awake.

use core::mem::size_of;
use core::ptr::read_unaligned;

use crate::win32::*;

/// Asks Windows to run this process on efficient cores at a low clock (EcoQoS).
pub fn prefer_efficiency() {
    let state = PROCESS_POWER_THROTTLING_STATE {
        version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        control_mask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
        state_mask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
    };
    unsafe {
        SetProcessInformation(
            GetCurrentProcess(),
            PROCESS_POWER_THROTTLING_INFORMATION_CLASS,
            (&raw const state).cast(),
            size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
        )
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayState {
    Off,
    On,
}

/// A registration for display on and off notifications, sent as `WM_POWERBROADCAST`.
pub struct DisplayWatch(HANDLE);

impl DisplayWatch {
    pub fn register(hwnd: HWND) -> Option<Self> {
        let handle =
            unsafe { RegisterPowerSettingNotification(hwnd, &GUID_CONSOLE_DISPLAY_STATE, DEVICE_NOTIFY_WINDOW_HANDLE) };
        (!handle.is_null()).then_some(Self(handle))
    }
}

impl Drop for DisplayWatch {
    fn drop(&mut self) {
        unsafe { UnregisterPowerSettingNotification(self.0) };
    }
}

/// The display state that a `WM_POWERBROADCAST` message reports, if it reports one.
/// A dimmed display counts as on.
pub fn display_state(wparam: WPARAM, lparam: LPARAM) -> Option<DisplayState> {
    if wparam != PBT_POWERSETTINGCHANGE || lparam == 0 {
        return None;
    }
    let setting = lparam as *const POWERBROADCAST_SETTING;
    unsafe {
        if (*setting).power_setting != GUID_CONSOLE_DISPLAY_STATE || (*setting).data_length < 4 {
            return None;
        }
        let value = read_unaligned((&raw const (*setting).data).cast::<u32>());
        Some(if value == 0 { DisplayState::Off } else { DisplayState::On })
    }
}
