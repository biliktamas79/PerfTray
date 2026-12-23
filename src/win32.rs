//! Hand-written declarations of the Win32 functions, types and constants that PerfTray calls.
//! PerfTray uses no crates, so this module takes the place of the `windows-sys` crate.

use core::ffi::c_void;
use core::mem::size_of;

pub type BOOL = i32;
pub type HANDLE = *mut c_void;
pub type HWND = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HICON = *mut c_void;
pub type HBITMAP = *mut c_void;
pub type HMENU = *mut c_void;
pub type HKEY = *mut c_void;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type WNDPROC = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;
pub type HDC = *mut c_void;
pub type HGDIOBJ = *mut c_void;
pub type HMONITOR = *mut c_void;
pub type HWINEVENTHOOK = *mut c_void;
pub type WINEVENTPROC = unsafe extern "system" fn(HWINEVENTHOOK, u32, HWND, i32, i32, u32, u32);

pub const HWND_TOPMOST: HWND = -1isize as HWND;

/// The SDK defines this key as a 32-bit value that is sign-extended to the pointer width.
pub const HKEY_CURRENT_USER: HKEY = (0x8000_0001_u32 as i32) as isize as HKEY;

pub const ERROR_SUCCESS: i32 = 0;
pub const ERROR_FILE_NOT_FOUND: i32 = 2;
pub const ERROR_ALREADY_EXISTS: u32 = 183;
pub const ERROR_CLASS_ALREADY_EXISTS: u32 = 1410;

pub const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: isize = -4;
pub const SM_CXSMICON: i32 = 49;

pub const WM_NULL: u32 = 0x0000;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_ACTIVATE: u32 = 0x0006;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_PAINT: u32 = 0x000F;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WA_INACTIVE: usize = 0;
pub const VK_ESCAPE: usize = 0x1B;
pub const WM_SETTINGCHANGE: u32 = 0x001A;
pub const WM_COMMAND: u32 = 0x0111;
pub const WM_TIMER: u32 = 0x0113;
pub const WM_POWERBROADCAST: u32 = 0x0218;
pub const WM_MOUSEMOVE: u32 = 0x0200;
pub const WM_LBUTTONDBLCLK: u32 = 0x0203;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_APP: u32 = 0x8000;

pub const PBT_POWERSETTINGCHANGE: usize = 0x8013;
pub const DEVICE_NOTIFY_WINDOW_HANDLE: u32 = 0;
pub const GUID_CONSOLE_DISPLAY_STATE: GUID = GUID {
    data1: 0x6FE6_9556,
    data2: 0x704A,
    data3: 0x47A0,
    data4: [0x8F, 0x24, 0xC2, 0x8D, 0x93, 0x6F, 0xDA, 0x47],
};

pub const PROCESS_POWER_THROTTLING_INFORMATION_CLASS: i32 = 4;
pub const PROCESS_POWER_THROTTLING_CURRENT_VERSION: u32 = 1;
pub const PROCESS_POWER_THROTTLING_EXECUTION_SPEED: u32 = 0x1;

pub const WS_OVERLAPPED: u32 = 0;
pub const WS_POPUP: u32 = 0x8000_0000;
pub const WS_EX_TOPMOST: u32 = 0x0000_0008;
pub const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
pub const WS_EX_LAYERED: u32 = 0x0008_0000;
pub const WS_EX_NOACTIVATE: u32 = 0x0800_0000;
pub const CS_DBLCLKS: u32 = 0x0008;
pub const CS_DROPSHADOW: u32 = 0x0002_0000;
pub const GWL_EXSTYLE: i32 = -20;
pub const GW_HWNDPREV: u32 = 3;
pub const SW_HIDE: i32 = 0;
pub const SW_SHOWNORMAL: i32 = 1;
pub const SWP_NOSIZE: u32 = 0x0001;
pub const SWP_NOMOVE: u32 = 0x0002;
pub const SWP_NOACTIVATE: u32 = 0x0010;
pub const SWP_SHOWWINDOW: u32 = 0x0040;
pub const MONITOR_DEFAULTTONEAREST: u32 = 2;
pub const ULW_ALPHA: u32 = 0x0000_0002;
pub const AC_SRC_OVER: u8 = 0x00;
pub const AC_SRC_ALPHA: u8 = 0x01;

pub const WM_USER: u32 = 0x0400;
pub const TTS_ALWAYSTIP: u32 = 0x01;
pub const TTS_NOPREFIX: u32 = 0x02;
pub const TTF_IDISHWND: u32 = 0x0001;
pub const TTF_SUBCLASS: u32 = 0x0010;
pub const TTM_SETMAXTIPWIDTH: u32 = WM_USER + 24;
pub const TTM_ADDTOOLW: u32 = WM_USER + 50;
pub const TTM_UPDATETIPTEXTW: u32 = WM_USER + 57;

pub const EVENT_SYSTEM_FOREGROUND: u32 = 0x0003;
pub const EVENT_OBJECT_LOCATIONCHANGE: u32 = 0x800B;
pub const WINEVENT_OUTOFCONTEXT: u32 = 0x0000;
pub const WINEVENT_SKIPOWNPROCESS: u32 = 0x0002;
pub const OBJID_WINDOW: i32 = 0;
pub const CHILDID_SELF: i32 = 0;

pub const SRCCOPY: u32 = 0x00CC_0020;
pub const BK_TRANSPARENT: i32 = 1;
pub const PS_SOLID: i32 = 0;
pub const NULL_PEN: i32 = 8;
pub const FW_NORMAL: i32 = 400;
pub const FW_SEMIBOLD: i32 = 600;
pub const DEFAULT_CHARSET: u32 = 1;
pub const CLEARTYPE_QUALITY: u32 = 5;
pub const DT_LEFT: u32 = 0x0000;
pub const DT_RIGHT: u32 = 0x0002;
pub const DT_VCENTER: u32 = 0x0004;
pub const DT_SINGLELINE: u32 = 0x0020;
pub const DT_CALCRECT: u32 = 0x0400;
pub const DT_NOPREFIX: u32 = 0x0800;

pub const MF_STRING: u32 = 0x0000;
pub const MF_BYCOMMAND: u32 = 0x0000;
pub const MF_CHECKED: u32 = 0x0008;
pub const MF_POPUP: u32 = 0x0010;
pub const MF_SEPARATOR: u32 = 0x0800;
pub const TPM_RIGHTBUTTON: u32 = 0x0002;

pub const MB_OK: u32 = 0x0000_0000;
pub const MB_ICONINFORMATION: u32 = 0x0000_0040;
pub const MB_SETFOREGROUND: u32 = 0x0001_0000;

pub const NIM_ADD: u32 = 0;
pub const NIM_MODIFY: u32 = 1;
pub const NIM_DELETE: u32 = 2;
pub const NIF_MESSAGE: u32 = 0x1;
pub const NIF_ICON: u32 = 0x2;
pub const NIF_TIP: u32 = 0x4;

pub const BI_RGB: u32 = 0;
pub const DIB_RGB_COLORS: u32 = 0;

pub const REG_SZ: u32 = 1;
pub const REG_DWORD: u32 = 4;
pub const RRF_RT_REG_SZ: u32 = 0x0000_0002;
pub const RRF_RT_REG_DWORD: u32 = 0x0000_0010;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GUID {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct FILETIME {
    pub low: u32,
    pub high: u32,
}

impl FILETIME {
    pub fn ticks(self) -> u64 {
        (u64::from(self.high) << 32) | u64::from(self.low)
    }
}

#[repr(C)]
#[derive(Default)]
#[allow(dead_code, reason = "every field is part of the C layout")]
pub struct MEMORYSTATUSEX {
    pub length: u32,
    pub memory_load: u32,
    pub total_phys: u64,
    pub avail_phys: u64,
    pub total_page_file: u64,
    pub avail_page_file: u64,
    pub total_virtual: u64,
    pub avail_virtual: u64,
    pub avail_extended_virtual: u64,
}

#[repr(C)]
pub struct PROCESS_POWER_THROTTLING_STATE {
    pub version: u32,
    pub control_mask: u32,
    pub state_mask: u32,
}

/// The fixed part of the setting that `WM_POWERBROADCAST` points to. `data` holds `data_length` bytes.
#[repr(C)]
pub struct POWERBROADCAST_SETTING {
    pub power_setting: GUID,
    pub data_length: u32,
    pub data: [u8; 1],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

/// The Common Controls 6 layout, with `reserved`.
#[repr(C)]
#[allow(dead_code, reason = "every field is part of the C layout")]
pub struct TOOLINFOW {
    pub size: u32,
    pub flags: u32,
    pub hwnd: HWND,
    pub id: usize,
    pub rect: RECT,
    pub instance: HINSTANCE,
    pub text: *mut u16,
    pub lparam: LPARAM,
    pub reserved: *mut c_void,
}

#[repr(C)]
pub struct SIZE {
    pub cx: i32,
    pub cy: i32,
}

#[repr(C)]
pub struct BLENDFUNCTION {
    pub blend_op: u8,
    pub blend_flags: u8,
    pub source_constant_alpha: u8,
    pub alpha_format: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
#[allow(dead_code, reason = "every field is part of the C layout")]
pub struct PAINTSTRUCT {
    pub hdc: HDC,
    pub erase: BOOL,
    pub paint: RECT,
    pub restore: BOOL,
    pub inc_update: BOOL,
    pub reserved: [u8; 32],
}

#[repr(C)]
#[derive(Default)]
#[allow(dead_code, reason = "every field is part of the C layout")]
pub struct MONITORINFO {
    pub size: u32,
    pub monitor: RECT,
    pub work: RECT,
    pub flags: u32,
}

#[repr(C)]
pub struct NOTIFYICONIDENTIFIER {
    pub size: u32,
    pub hwnd: HWND,
    pub id: u32,
    pub guid_item: GUID,
}

#[repr(C)]
#[allow(dead_code, reason = "every field is part of the C layout")]
pub struct MSG {
    pub hwnd: HWND,
    pub message: u32,
    pub wparam: WPARAM,
    pub lparam: LPARAM,
    pub time: u32,
    pub pt: POINT,
    pub private: u32,
}

#[repr(C)]
pub struct WNDCLASSEXW {
    pub size: u32,
    pub style: u32,
    pub window_proc: WNDPROC,
    pub class_extra: i32,
    pub window_extra: i32,
    pub instance: HINSTANCE,
    pub icon: HICON,
    pub cursor: *mut c_void,
    pub background: *mut c_void,
    pub menu_name: *const u16,
    pub class_name: *const u16,
    pub small_icon: HICON,
}

#[repr(C)]
pub struct ICONINFO {
    pub is_icon: BOOL,
    pub x_hotspot: u32,
    pub y_hotspot: u32,
    pub mask: HBITMAP,
    pub color: HBITMAP,
}

#[repr(C)]
pub struct BITMAPINFOHEADER {
    pub size: u32,
    pub width: i32,
    pub height: i32,
    pub planes: u16,
    pub bit_count: u16,
    pub compression: u32,
    pub size_image: u32,
    pub x_pels_per_meter: i32,
    pub y_pels_per_meter: i32,
    pub colors_used: u32,
    pub colors_important: u32,
}

#[repr(C)]
#[allow(dead_code, reason = "every field is part of the C layout")]
pub struct NOTIFYICONDATAW {
    pub size: u32,
    pub hwnd: HWND,
    pub id: u32,
    pub flags: u32,
    pub callback_message: u32,
    pub icon: HICON,
    pub tip: [u16; 128],
    pub state: u32,
    pub state_mask: u32,
    pub info: [u16; 256],
    pub timeout_or_version: u32,
    pub info_title: [u16; 64],
    pub info_flags: u32,
    pub guid_item: GUID,
    pub balloon_icon: HICON,
}

#[cfg(target_pointer_width = "64")]
const _: () = {
    assert!(size_of::<MEMORYSTATUSEX>() == 64);
    assert!(size_of::<MSG>() == 48);
    assert!(size_of::<WNDCLASSEXW>() == 80);
    assert!(size_of::<ICONINFO>() == 32);
    assert!(size_of::<BITMAPINFOHEADER>() == 40);
    assert!(size_of::<NOTIFYICONDATAW>() == 976);
    assert!(size_of::<PROCESS_POWER_THROTTLING_STATE>() == 12);
    assert!(size_of::<PAINTSTRUCT>() == 72);
    assert!(size_of::<MONITORINFO>() == 40);
    assert!(size_of::<NOTIFYICONIDENTIFIER>() == 40);
    assert!(size_of::<SIZE>() == 8);
    assert!(size_of::<BLENDFUNCTION>() == 4);
    assert!(size_of::<TOOLINFOW>() == 72);
};

#[link(name = "kernel32")]
unsafe extern "system" {
    pub fn GetSystemTimes(idle: *mut FILETIME, kernel: *mut FILETIME, user: *mut FILETIME) -> BOOL;
    pub fn GlobalMemoryStatusEx(buffer: *mut MEMORYSTATUSEX) -> BOOL;
    pub fn CreateMutexW(attributes: *const c_void, initial_owner: BOOL, name: *const u16) -> HANDLE;
    pub fn GetLastError() -> u32;
    pub fn GetModuleHandleW(module_name: *const u16) -> HINSTANCE;
    pub fn GetModuleFileNameW(module: HINSTANCE, file_name: *mut u16, size: u32) -> u32;
    pub fn GetCurrentProcess() -> HANDLE;
    pub fn SetProcessInformation(
        process: HANDLE,
        information_class: i32,
        information: *const c_void,
        information_size: u32,
    ) -> BOOL;
}

#[link(name = "user32")]
unsafe extern "system" {
    pub fn SetProcessDpiAwarenessContext(value: isize) -> BOOL;
    pub fn GetDpiForSystem() -> u32;
    pub fn GetDpiForWindow(hwnd: HWND) -> u32;
    pub fn GetSystemMetricsForDpi(index: i32, dpi: u32) -> i32;
    pub fn FindWindowW(class_name: *const u16, window_name: *const u16) -> HWND;
    pub fn RegisterClassExW(class: *const WNDCLASSEXW) -> u16;
    #[allow(clippy::too_many_arguments)]
    pub fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: HWND,
        menu: HMENU,
        instance: HINSTANCE,
        param: *const c_void,
    ) -> HWND;
    pub fn DefWindowProcW(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT;
    pub fn DestroyWindow(hwnd: HWND) -> BOOL;
    pub fn GetMessageW(message: *mut MSG, hwnd: HWND, filter_min: u32, filter_max: u32) -> BOOL;
    pub fn TranslateMessage(message: *const MSG) -> BOOL;
    pub fn DispatchMessageW(message: *const MSG) -> LRESULT;
    pub fn PostMessageW(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> BOOL;
    pub fn SendMessageW(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT;
    pub fn PostQuitMessage(exit_code: i32);
    pub fn RegisterWindowMessageW(name: *const u16) -> u32;
    pub fn SetCoalescableTimer(
        hwnd: HWND,
        id: usize,
        elapse_ms: u32,
        timer_func: *const c_void,
        tolerance_ms: u32,
    ) -> usize;
    pub fn KillTimer(hwnd: HWND, id: usize) -> BOOL;
    pub fn RegisterPowerSettingNotification(recipient: HANDLE, setting: *const GUID, flags: u32) -> HANDLE;
    pub fn UnregisterPowerSettingNotification(handle: HANDLE) -> BOOL;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn AppendMenuW(menu: HMENU, flags: u32, id: usize, text: *const u16) -> BOOL;
    pub fn TrackPopupMenu(
        menu: HMENU,
        flags: u32,
        x: i32,
        y: i32,
        reserved: i32,
        hwnd: HWND,
        rect: *const c_void,
    ) -> BOOL;
    pub fn DestroyMenu(menu: HMENU) -> BOOL;
    pub fn CheckMenuRadioItem(menu: HMENU, first: u32, last: u32, check: u32, flags: u32) -> BOOL;
    pub fn MessageBoxW(hwnd: HWND, text: *const u16, caption: *const u16, flags: u32) -> i32;
    pub fn SetForegroundWindow(hwnd: HWND) -> BOOL;
    pub fn GetCursorPos(point: *mut POINT) -> BOOL;
    pub fn CreateIconIndirect(info: *const ICONINFO) -> HICON;
    pub fn DestroyIcon(icon: HICON) -> BOOL;
    pub fn ShowWindow(hwnd: HWND, command: i32) -> BOOL;
    pub fn IsWindowVisible(hwnd: HWND) -> BOOL;
    pub fn SetWindowPos(hwnd: HWND, insert_after: HWND, x: i32, y: i32, width: i32, height: i32, flags: u32) -> BOOL;
    pub fn GetClientRect(hwnd: HWND, rect: *mut RECT) -> BOOL;
    pub fn InvalidateRect(hwnd: HWND, rect: *const RECT, erase: BOOL) -> BOOL;
    pub fn BeginPaint(hwnd: HWND, paint: *mut PAINTSTRUCT) -> HDC;
    pub fn EndPaint(hwnd: HWND, paint: *const PAINTSTRUCT) -> BOOL;
    pub fn FillRect(hdc: HDC, rect: *const RECT, brush: HGDIOBJ) -> i32;
    pub fn FrameRect(hdc: HDC, rect: *const RECT, brush: HGDIOBJ) -> i32;
    pub fn DrawTextW(hdc: HDC, text: *const u16, count: i32, rect: *mut RECT, format: u32) -> i32;
    pub fn MonitorFromRect(rect: *const RECT, flags: u32) -> HMONITOR;
    pub fn MonitorFromWindow(hwnd: HWND, flags: u32) -> HMONITOR;
    pub fn GetMonitorInfoW(monitor: HMONITOR, info: *mut MONITORINFO) -> BOOL;
    pub fn FindWindowExW(parent: HWND, child_after: HWND, class_name: *const u16, window_name: *const u16) -> HWND;
    pub fn GetWindowRect(hwnd: HWND, rect: *mut RECT) -> BOOL;
    pub fn GetWindowLongPtrW(hwnd: HWND, index: i32) -> isize;
    pub fn GetWindow(hwnd: HWND, command: u32) -> HWND;
    pub fn GetWindowThreadProcessId(hwnd: HWND, process_id: *mut u32) -> u32;
    pub fn SetWinEventHook(
        event_min: u32,
        event_max: u32,
        module: HINSTANCE,
        callback: WINEVENTPROC,
        process_id: u32,
        thread_id: u32,
        flags: u32,
    ) -> HWINEVENTHOOK;
    pub fn UnhookWinEvent(hook: HWINEVENTHOOK) -> BOOL;
    #[allow(clippy::too_many_arguments)]
    pub fn UpdateLayeredWindow(
        hwnd: HWND,
        screen_dc: HDC,
        position: *const POINT,
        size: *const SIZE,
        source_dc: HDC,
        source_position: *const POINT,
        color_key: u32,
        blend: *const BLENDFUNCTION,
        flags: u32,
    ) -> BOOL;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    pub fn CreateDIBSection(
        hdc: *mut c_void,
        info: *const BITMAPINFOHEADER,
        usage: u32,
        bits: *mut *mut c_void,
        section: HANDLE,
        offset: u32,
    ) -> HBITMAP;
    pub fn CreateBitmap(width: i32, height: i32, planes: u32, bit_count: u32, bits: *const c_void) -> HBITMAP;
    pub fn DeleteObject(object: *mut c_void) -> BOOL;
    pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
    pub fn CreateCompatibleBitmap(hdc: HDC, width: i32, height: i32) -> HBITMAP;
    pub fn DeleteDC(hdc: HDC) -> BOOL;
    pub fn SelectObject(hdc: HDC, object: HGDIOBJ) -> HGDIOBJ;
    pub fn GetStockObject(index: i32) -> HGDIOBJ;
    #[allow(clippy::too_many_arguments)]
    pub fn BitBlt(
        target: HDC,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        source: HDC,
        source_x: i32,
        source_y: i32,
        operation: u32,
    ) -> BOOL;
    pub fn CreateSolidBrush(color: u32) -> HGDIOBJ;
    pub fn CreatePen(style: i32, width: i32, color: u32) -> HGDIOBJ;
    #[allow(clippy::too_many_arguments)]
    pub fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike_out: u32,
        char_set: u32,
        out_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch_and_family: u32,
        face_name: *const u16,
    ) -> HGDIOBJ;
    pub fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    pub fn SetTextColor(hdc: HDC, color: u32) -> u32;
    pub fn Polygon(hdc: HDC, points: *const POINT, count: i32) -> BOOL;
    pub fn Polyline(hdc: HDC, points: *const POINT, count: i32) -> BOOL;
}

#[link(name = "shell32")]
unsafe extern "system" {
    pub fn Shell_NotifyIconW(message: u32, data: *const NOTIFYICONDATAW) -> BOOL;
    pub fn Shell_NotifyIconGetRect(identifier: *const NOTIFYICONIDENTIFIER, rect: *mut RECT) -> i32;
    pub fn ShellExecuteW(
        hwnd: HWND,
        operation: *const u16,
        file: *const u16,
        parameters: *const u16,
        directory: *const u16,
        show_command: i32,
    ) -> HINSTANCE;
}

#[link(name = "advapi32")]
unsafe extern "system" {
    pub fn RegGetValueW(
        key: HKEY,
        sub_key: *const u16,
        value: *const u16,
        flags: u32,
        value_type: *mut u32,
        data: *mut c_void,
        data_size: *mut u32,
    ) -> i32;
    pub fn RegSetKeyValueW(
        key: HKEY,
        sub_key: *const u16,
        value_name: *const u16,
        value_type: u32,
        data: *const c_void,
        data_size: u32,
    ) -> i32;
    pub fn RegDeleteKeyValueW(key: HKEY, sub_key: *const u16, value_name: *const u16) -> i32;
}

/// A NUL-terminated UTF-16 copy of `text`, for the `W` functions.
pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}
