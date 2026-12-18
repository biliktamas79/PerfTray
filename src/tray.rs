//! The icon in the notification area: add it, change its picture and tooltip, and remove it.

use core::mem::{replace, size_of, zeroed};

use crate::win32::*;

const ICON_ID: u32 = 1;
const TOOLTIP_CHARS: usize = 127;

pub struct TrayIcon {
    data: NOTIFYICONDATAW,
}

impl TrayIcon {
    pub fn new(hwnd: HWND, callback_message: u32) -> Self {
        let mut data: NOTIFYICONDATAW = unsafe { zeroed() };
        data.size = size_of::<NOTIFYICONDATAW>() as u32;
        data.hwnd = hwnd;
        data.id = ICON_ID;
        data.flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        data.callback_message = callback_message;
        Self { data }
    }

    /// Changes the tooltip and, when `new_icon` is given, the picture. Destroys the old picture
    /// only after the shell has the new one. Adds the icon when the shell does not have it yet.
    pub fn update(&mut self, new_icon: Option<HICON>, tooltip: &str) {
        let old_icon = new_icon.map(|icon| replace(&mut self.data.icon, icon));
        copy_tooltip(&mut self.data.tip, tooltip);
        if !self.notify(NIM_MODIFY) {
            self.add();
        }
        if let Some(old_icon) = old_icon.filter(|icon| !icon.is_null()) {
            unsafe { DestroyIcon(old_icon) };
        }
    }

    /// The screen rectangle of the icon, also in the overflow area when that is open.
    pub fn icon_rect(&self) -> Option<RECT> {
        let identifier = NOTIFYICONIDENTIFIER {
            size: size_of::<NOTIFYICONIDENTIFIER>() as u32,
            hwnd: self.data.hwnd,
            id: ICON_ID,
            guid_item: GUID::default(),
        };
        let mut rect = RECT::default();
        let result = unsafe { Shell_NotifyIconGetRect(&identifier, &mut rect) };
        (result >= 0).then_some(rect)
    }

    /// Adds the icon again, for example after Explorer restarts.
    pub fn add(&self) {
        self.notify(NIM_ADD);
    }

    fn notify(&self, message: u32) -> bool {
        unsafe { Shell_NotifyIconW(message, &self.data) != 0 }
    }
}

impl Drop for TrayIcon {
    fn drop(&mut self) {
        self.notify(NIM_DELETE);
        if !self.data.icon.is_null() {
            unsafe { DestroyIcon(self.data.icon) };
        }
    }
}

fn copy_tooltip(target: &mut [u16; 128], text: &str) {
    target.fill(0);
    for (slot, unit) in target.iter_mut().take(TOOLTIP_CHARS).zip(text.encode_utf16()) {
        *slot = unit;
    }
}
