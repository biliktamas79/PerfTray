//! The settings that PerfTray keeps between runs, under HKCU\Software\PerfTray.

use crate::registry;
use crate::win32::HKEY_CURRENT_USER;

const SETTINGS_KEY: &str = r"Software\PerfTray";
const SMOOTHING_VALUE: &str = "SmoothingSeconds";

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
