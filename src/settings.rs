//! The settings that PerfTray keeps between runs, under HKCU\Software\PerfTray.

use crate::registry;
use crate::win32::HKEY_CURRENT_USER;

const SETTINGS_KEY: &str = r"Software\PerfTray";
const SMOOTHING_VALUE: &str = "SmoothingSeconds";
const ALL_SCREENS_VALUE: &str = "ShowOnAllScreens";
const OVERLAY_OFFSET_VALUE: &str = "OverlayOffset";
const DEFAULT_OVERLAY_OFFSET: i32 = 12;

pub const LONGEST_SMOOTHING_SECONDS: u32 = 5;
pub const SMOOTHING_CHOICES: [u32; 3] = [2, 3, LONGEST_SMOOTHING_SECONDS];
const DEFAULT_SMOOTHING_SECONDS: u32 = 5;

/// The stored smoothing window in seconds. A missing or unknown value gives the default.
pub fn smoothing_seconds() -> u32 {
    registry::read_dword(HKEY_CURRENT_USER, SETTINGS_KEY, SMOOTHING_VALUE)
        .filter(|seconds| SMOOTHING_CHOICES.contains(seconds))
        .unwrap_or(DEFAULT_SMOOTHING_SECONDS)
}

pub fn save_smoothing_seconds(seconds: u32) -> bool {
    registry::write_dword(HKEY_CURRENT_USER, SETTINGS_KEY, SMOOTHING_VALUE, seconds)
}

/// True when the meter must also show on the second taskbars. It is off until the user turns it on.
pub fn shows_on_all_screens() -> bool {
    registry::read_dword(HKEY_CURRENT_USER, SETTINGS_KEY, ALL_SCREENS_VALUE) == Some(1)
}

pub fn save_shows_on_all_screens(on: bool) -> bool {
    registry::write_dword(HKEY_CURRENT_USER, SETTINGS_KEY, ALL_SCREENS_VALUE, u32::from(on))
}

/// The space between the meter and an end of a second taskbar, in pixels at 96 DPI: 0 or more
/// from the left end, negative from the right end. On a vertical taskbar, 0 or more is from the
/// top end and negative from the bottom end. The user sets it in the registry only. The
/// DWORD holds the value as a signed 32-bit number, as `Set-ItemProperty -Type DWord` writes it.
pub fn overlay_offset() -> i32 {
    registry::read_dword(HKEY_CURRENT_USER, SETTINGS_KEY, OVERLAY_OFFSET_VALUE).map_or(DEFAULT_OVERLAY_OFFSET, |value| value as i32)
}
