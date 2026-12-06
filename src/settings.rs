use std::ptr::{null, null_mut};

use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegGetValueW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
    KEY_WRITE, REG_DWORD, REG_OPTION_NON_VOLATILE, RRF_RT_REG_DWORD,
};

/// Registry key under HKEY_CURRENT_USER that holds every setting.
const SUBKEY: &str = "Software\\CapsLang";

/// Reads a number value by name. Returns `default` when the key or the value is missing.
pub fn get(name: &str, default: u32) -> u32 {
    let subkey = wide(SUBKEY);
    let value_name = wide(name);
    let mut data: u32 = 0;
    let mut size = std::mem::size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            value_name.as_ptr(),
            RRF_RT_REG_DWORD,
            null_mut(),
            &mut data as *mut u32 as *mut _,
            &mut size,
        )
    };
    if status == 0 {
        data
    } else {
        default
    }
}

/// Writes a number value by name, creating the key when it does not exist yet.
pub fn set(name: &str, value: u32) {
    let subkey = wide(SUBKEY);
    let value_name = wide(name);
    let mut key: HKEY = null_mut();
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            null(),
            &mut key,
            null_mut(),
        )
    };
    if status != 0 {
        return;
    }
    let bytes = value.to_le_bytes();
    unsafe {
        RegSetValueExW(key, value_name.as_ptr(), 0, REG_DWORD, bytes.as_ptr(), 4);
        RegCloseKey(key);
    }
}

/// Encodes a string as a null-terminated UTF-16 buffer for Win32 calls.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::{get, set};

    #[test]
    fn settings_round_trip_returns_written_value() {
        set("TestRoundTrip", 7);
        assert_eq!(get("TestRoundTrip", 0), 7);
    }

    #[test]
    fn settings_missing_name_returns_default() {
        assert_eq!(get("TestMissingName", 5), 5);
    }
}
