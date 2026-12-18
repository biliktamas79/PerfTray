//! The "Start with Windows" entry: a value under HKCU\Software\Microsoft\Windows\CurrentVersion\Run.

use crate::registry;
use crate::system;
use crate::win32::HKEY_CURRENT_USER;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE_NAME: &str = "PerfTray";

pub struct Autostart {
    command: String,
}

impl Autostart {
    pub fn for_this_exe() -> Option<Self> {
        let exe = system::exe_path()?;
        Some(Self {
            command: format!("\"{exe}\""),
        })
    }

    /// True when the Run entry starts this exe. An entry for a copy in another folder does not count.
    pub fn is_enabled(&self) -> bool {
        registry::read_string(HKEY_CURRENT_USER, RUN_KEY, VALUE_NAME)
            .is_some_and(|command| command.eq_ignore_ascii_case(&self.command))
    }

    pub fn set_enabled(&self, enabled: bool) -> bool {
        if enabled {
            registry::write_string(HKEY_CURRENT_USER, RUN_KEY, VALUE_NAME, &self.command)
        } else {
            registry::delete_value(HKEY_CURRENT_USER, RUN_KEY, VALUE_NAME)
        }
    }
}
