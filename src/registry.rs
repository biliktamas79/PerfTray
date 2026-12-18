//! Small helpers for the registry values that PerfTray reads and writes.

use core::mem::size_of;
use core::ptr::null_mut;

use crate::win32::*;

pub fn read_dword(key: HKEY, sub_key: &str, value: &str) -> Option<u32> {
    let (sub_key, value) = (wide(sub_key), wide(value));
    let mut data = 0u32;
    let mut size = size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            key,
            sub_key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_DWORD,
            null_mut(),
            (&raw mut data).cast(),
            &mut size,
        )
    };
    (status == ERROR_SUCCESS).then_some(data)
}

pub fn read_string(key: HKEY, sub_key: &str, value: &str) -> Option<String> {
    let (sub_key, value) = (wide(sub_key), wide(value));
    let read = |data: *mut u16, size: &mut u32| unsafe {
        RegGetValueW(key, sub_key.as_ptr(), value.as_ptr(), RRF_RT_REG_SZ, null_mut(), data.cast(), size)
    };
    let mut size = 0u32;
    if read(null_mut(), &mut size) != ERROR_SUCCESS {
        return None;
    }
    let mut buffer = vec![0u16; (size as usize).div_ceil(2)];
    if read(buffer.as_mut_ptr(), &mut size) != ERROR_SUCCESS {
        return None;
    }
    let length = buffer.iter().position(|&unit| unit == 0).unwrap_or(buffer.len());
    Some(String::from_utf16_lossy(&buffer[..length]))
}

pub fn write_string(key: HKEY, sub_key: &str, value: &str, data: &str) -> bool {
    let data: Vec<u8> = wide(data).iter().flat_map(|unit| unit.to_le_bytes()).collect();
    set_value(key, sub_key, value, REG_SZ, &data)
}

pub fn write_dword(key: HKEY, sub_key: &str, value: &str, data: u32) -> bool {
    set_value(key, sub_key, value, REG_DWORD, &data.to_le_bytes())
}

/// Writes the value. `RegSetKeyValueW` makes the subkey when it does not exist.
fn set_value(key: HKEY, sub_key: &str, value: &str, value_type: u32, data: &[u8]) -> bool {
    let (sub_key, value) = (wide(sub_key), wide(value));
    let status = unsafe {
        RegSetKeyValueW(
            key,
            sub_key.as_ptr(),
            value.as_ptr(),
            value_type,
            data.as_ptr().cast(),
            data.len() as u32,
        )
    };
    status == ERROR_SUCCESS
}

/// Deletes the value. A value that does not exist counts as deleted.
pub fn delete_value(key: HKEY, sub_key: &str, value: &str) -> bool {
    let (sub_key, value) = (wide(sub_key), wide(value));
    let status = unsafe { RegDeleteKeyValueW(key, sub_key.as_ptr(), value.as_ptr()) };
    status == ERROR_SUCCESS || status == ERROR_FILE_NOT_FOUND
}
