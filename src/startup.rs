#![allow(dead_code)]

use std::ptr::{null, null_mut};

use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegGetValueW, RegOpenKeyExW, RegSetValueExW,
    HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ,
    RRF_RT_REG_SZ,
};

/// Run key under HKEY_CURRENT_USER that Windows reads at sign-in.
const RUN_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
/// Name of the Run key value and of the scheduled task.
const NAME: &str = "CapsLang";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Level {
    Off,
    Low,
    High,
    Highest,
}

impl Level {
    /// Maps a stored number to a level. Unknown numbers give Off.
    pub fn from_number(n: u32) -> Level {
        from_number(n)
    }

    /// The stored number for this level (0 to 3).
    pub fn number(self) -> u32 {
        match self {
            Level::Off => 0,
            Level::Low => 1,
            Level::High => 2,
            Level::Highest => 3,
        }
    }
}

/// Maps a stored number to a level. Unknown numbers give Off.
pub fn from_number(n: u32) -> Level {
    match n {
        1 => Level::Low,
        2 => Level::High,
        3 => Level::Highest,
        _ => Level::Off,
    }
}

/// Builds the Task Scheduler XML for a sign-in task that runs `exe`.
pub fn task_xml(level: Level, exe: &str) -> String {
    let (run_level, priority) = match level {
        Level::Highest => ("HighestAvailable", 1),
        Level::High => ("LeastPrivilege", 2),
        Level::Off | Level::Low => ("LeastPrivilege", 4),
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <Triggers>
    <LogonTrigger>
      <Enabled>true</Enabled>
    </LogonTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>{run_level}</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <Enabled>true</Enabled>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>{priority}</Priority>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>"{}"</Command>
    </Exec>
  </Actions>
</Task>
"#,
        xml_escape(exe)
    )
}

/// Arguments for the Windows task tool that create the task from an XML file.
pub fn create_args(xml_path: &str) -> String {
    format!("/Create /TN {NAME} /XML \"{xml_path}\" /F")
}

/// Arguments for the Windows task tool that delete the task.
pub fn delete_args() -> String {
    format!("/Delete /TN {NAME} /F")
}

/// Writes the Run key value that starts `exe` at sign-in.
pub fn set_run_key(exe: &str) {
    let subkey = wide(RUN_SUBKEY);
    let value_name = wide(NAME);
    let data = wide(&format!("\"{exe}\""));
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
    unsafe {
        RegSetValueExW(
            key,
            value_name.as_ptr(),
            0,
            REG_SZ,
            data.as_ptr() as *const u8,
            (data.len() * 2) as u32,
        );
        RegCloseKey(key);
    }
}

/// Deletes the Run key value. A missing value or key is not an error.
pub fn clear_run_key() {
    let subkey = wide(RUN_SUBKEY);
    let value_name = wide(NAME);
    let mut key: HKEY = null_mut();
    let status = unsafe {
        RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_SET_VALUE, &mut key)
    };
    if status != 0 {
        return;
    }
    unsafe {
        RegDeleteValueW(key, value_name.as_ptr());
        RegCloseKey(key);
    }
}

/// True when the Run key value exists.
pub fn has_run_key() -> bool {
    let subkey = wide(RUN_SUBKEY);
    let value_name = wide(NAME);
    let mut size: u32 = 0;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            value_name.as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            &mut size,
        )
    };
    status == 0
}

/// Escapes the five XML special characters.
fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Encodes a string as a null-terminated UTF-16 buffer for Win32 calls.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn common_checks(xml: &str) {
        assert!(xml.contains("<LogonTrigger>"));
        assert!(xml.contains("<Command>\"C:\\CapsLang\\CapsLang.exe\"</Command>"));
        assert!(xml.contains("<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>"));
        assert!(xml.contains("<DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>"));
        assert!(xml.contains("<StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>"));
        assert!(xml.contains("<MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>"));
    }

    #[test]
    fn startup_level_from_number_maps_known_and_unknown() {
        assert_eq!(from_number(0), Level::Off);
        assert_eq!(from_number(1), Level::Low);
        assert_eq!(from_number(2), Level::High);
        assert_eq!(from_number(3), Level::Highest);
        assert_eq!(from_number(9), Level::Off);
    }

    #[test]
    fn startup_level_number_round_trips() {
        for n in 0..4 {
            assert_eq!(from_number(n).number(), n);
        }
    }

    #[test]
    fn startup_task_xml_high_uses_least_privilege_and_priority_2() {
        let xml = task_xml(Level::High, "C:\\CapsLang\\CapsLang.exe");
        assert!(xml.contains("<RunLevel>LeastPrivilege</RunLevel>"));
        assert!(xml.contains("<Priority>2</Priority>"));
        common_checks(&xml);
    }

    #[test]
    fn startup_task_xml_highest_uses_highest_available_and_priority_1() {
        let xml = task_xml(Level::Highest, "C:\\CapsLang\\CapsLang.exe");
        assert!(xml.contains("<RunLevel>HighestAvailable</RunLevel>"));
        assert!(xml.contains("<Priority>1</Priority>"));
        common_checks(&xml);
    }

    #[test]
    fn startup_task_xml_escapes_exe_path() {
        let xml = task_xml(Level::High, "C:\\A&B\\<x>.exe");
        assert!(xml.contains("<Command>\"C:\\A&amp;B\\&lt;x&gt;.exe\"</Command>"));
        assert!(!xml.contains("A&B"));
        assert!(!xml.contains("<x>"));
    }

    #[test]
    fn startup_args_create_points_at_xml_file() {
        assert_eq!(
            create_args("C:\\Temp\\capslang.xml"),
            "/Create /TN CapsLang /XML \"C:\\Temp\\capslang.xml\" /F"
        );
    }

    #[test]
    fn startup_args_delete_names_task() {
        assert_eq!(delete_args(), "/Delete /TN CapsLang /F");
    }
}
