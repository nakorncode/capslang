use std::os::windows::process::CommandExt;
use std::process::{self, Command};
use std::sync::atomic::{AtomicU32, Ordering};
use std::{env, fs, path::PathBuf};

use windows::core::PCWSTR;
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegFlushKey, RegGetValueW, RegSetValueExW,
    HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_SZ, RRF_RT_REG_SZ,
};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const TASK_NAME: &str = r"NakornCode\CapsLang";
const STARTUP_TASK_NAME: &str = r"NakornCode\CapsLang Startup";
const STARTUP_ARGUMENT: &str = "--startup";
const RUN_VALUE_NAME: &str = "CapsLang";
const RUN_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

pub fn remove_legacy_startup_shortcut() {
    if let Some(startup) = startup_folder() {
        let shortcut = startup.join("CapsLang.lnk");
        let _ = fs::remove_file(shortcut);
    }
}

pub fn has_startup_argument(args: &[String]) -> bool {
    args.iter().any(|arg| arg == STARTUP_ARGUMENT)
}

pub fn launch_on_startup_is_on(run_key_present: bool, legacy_logon_autostart: bool) -> bool {
    run_key_present || legacy_logon_autostart
}

pub fn legacy_logon_autostart(task_xml: &str) -> bool {
    task_xml.contains("<LogonTrigger>") && !task_settings_disabled(task_xml)
}

pub fn handoff_task_xml(exe_path: &str, user_id: &str) -> String {
    let command = xml_escape(exe_path);
    let user = xml_escape(user_id);
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Author>NakornCode</Author>
    <Description>Start CapsLang elevated on demand so CapsLock works in administrator windows.</Description>
  </RegistrationInfo>
  <Triggers />
  <Principals>
    <Principal id="Author">
      <UserId>{user}</UserId>
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>HighestAvailable</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>true</AllowHardTerminate>
    <StartWhenAvailable>true</StartWhenAvailable>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <Enabled>true</Enabled>
    <Hidden>true</Hidden>
    <RunOnlyIfIdle>false</RunOnlyIfIdle>
    <WakeToRun>false</WakeToRun>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>4</Priority>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>{command}</Command>
    </Exec>
  </Actions>
</Task>
"#
    )
}

/// Runs elevated at this user's sign-in, before the Run key (which waits for Explorer).
pub fn startup_task_xml(exe_path: &str, user_id: &str) -> String {
    let command = xml_escape(exe_path);
    let user = xml_escape(user_id);
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Author>NakornCode</Author>
    <Description>Start CapsLang at this user's sign-in, elevated, without depending on the Run key.</Description>
  </RegistrationInfo>
  <Triggers>
    <LogonTrigger>
      <Enabled>true</Enabled>
      <UserId>{user}</UserId>
    </LogonTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <UserId>{user}</UserId>
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>HighestAvailable</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>true</AllowHardTerminate>
    <StartWhenAvailable>true</StartWhenAvailable>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <Enabled>true</Enabled>
    <Hidden>true</Hidden>
    <RunOnlyIfIdle>false</RunOnlyIfIdle>
    <WakeToRun>false</WakeToRun>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>0</Priority>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>{command}</Command>
      <Arguments>{STARTUP_ARGUMENT}</Arguments>
    </Exec>
  </Actions>
</Task>
"#
    )
}

pub fn is_startup_enabled() -> bool {
    launch_on_startup_is_on(
        run_key_present() || startup_task_exists(),
        query_task_xml(TASK_NAME)
            .map(|xml| legacy_logon_autostart(&xml))
            .unwrap_or(false),
    )
}

pub fn is_high_priority_startup_enabled() -> bool {
    startup_task_exists()
}

pub fn ensure_registered(launch_on_startup: bool, high_priority: bool) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe = exe.to_string_lossy();
    register_handoff_task(&exe)?;

    if high_priority {
        register_startup_task(&exe)?;
        set_run_key(false, &exe)
    } else {
        delete_startup_task()?;
        set_run_key(launch_on_startup, &exe)
    }
}

pub fn run_task() -> Result<(), String> {
    let status = Command::new("schtasks")
        .args(["/Run", "/TN", TASK_NAME])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| e.to_string())?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("schtasks /Run failed with {status}"))
    }
}

pub fn task_exists() -> bool {
    query_task_xml(TASK_NAME).is_some()
}

fn startup_task_exists() -> bool {
    query_task_xml(STARTUP_TASK_NAME).is_some()
}

fn register_handoff_task(exe: &str) -> Result<(), String> {
    create_task(TASK_NAME, &handoff_task_xml(exe, &current_user_id()))
}

fn register_startup_task(exe: &str) -> Result<(), String> {
    create_task(
        STARTUP_TASK_NAME,
        &startup_task_xml(exe, &current_user_id()),
    )
}

fn create_task(name: &str, xml: &str) -> Result<(), String> {
    let path = task_file_path();
    write_utf16_le(&path, xml).map_err(|e| e.to_string())?;

    let status = Command::new("schtasks")
        .args(["/Create", "/F", "/TN", name, "/XML"])
        .arg(&path)
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| e.to_string())?;

    let _ = fs::remove_file(&path);

    if status.success() {
        Ok(())
    } else {
        Err(format!("schtasks /Create {name} failed with {status}"))
    }
}

/// A task file no other caller can be writing, so a menu toggle cannot clobber a registration.
fn task_file_path() -> PathBuf {
    static SEQUENCE: AtomicU32 = AtomicU32::new(0);
    let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    env::temp_dir().join(format!("CapsLang-task-{}-{sequence}.xml", process::id()))
}

fn delete_startup_task() -> Result<(), String> {
    if !startup_task_exists() {
        return Ok(());
    }

    let status = Command::new("schtasks")
        .args(["/Delete", "/TN", STARTUP_TASK_NAME, "/F"])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| e.to_string())?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("schtasks /Delete failed with {status}"))
    }
}

fn current_user_id() -> String {
    let user = env::var("USERNAME").unwrap_or_default();
    match env::var("USERDOMAIN") {
        Ok(domain) if !domain.is_empty() && !user.is_empty() => format!("{domain}\\{user}"),
        _ => user,
    }
}

fn write_utf16_le(path: &std::path::Path, xml: &str) -> std::io::Result<()> {
    let mut bytes = vec![0xFF, 0xFE];
    for unit in xml.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    fs::write(path, bytes)
}

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn task_settings_disabled(task_xml: &str) -> bool {
    let Some(start) = task_xml.find("<Settings>") else {
        return false;
    };
    let settings = &task_xml[start..];
    let end = settings.find("</Settings>").unwrap_or(settings.len());
    settings[..end].contains("<Enabled>false</Enabled>")
}

fn query_task_xml(name: &str) -> Option<String> {
    let output = Command::new("schtasks")
        .args(["/Query", "/TN", name, "/XML"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    decode_task_xml(&output.stdout)
}

fn decode_task_xml(bytes: &[u8]) -> Option<String> {
    if looks_like_utf16_le(bytes) {
        decode_utf16_le(bytes)
    } else {
        String::from_utf8(bytes.to_vec()).ok()
    }
}

fn looks_like_utf16_le(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0xFF, 0xFE])
        || (bytes.len() >= 4 && bytes.len().is_multiple_of(2) && bytes[1] == 0 && bytes[3] == 0)
}

fn decode_utf16_le(bytes: &[u8]) -> Option<String> {
    let data = if bytes.starts_with(&[0xFF, 0xFE]) {
        &bytes[2..]
    } else {
        bytes
    };
    let (chunks, remainder) = data.as_chunks::<2>();
    if !remainder.is_empty() {
        return None;
    }
    let units: Vec<u16> = chunks
        .iter()
        .map(|chunk| u16::from_le_bytes(*chunk))
        .collect();
    String::from_utf16(&units).ok()
}

fn run_key_present() -> bool {
    run_key_value().is_some_and(|value| !value.trim().is_empty())
}

fn set_run_key(enabled: bool, exe: &str) -> Result<(), String> {
    let subkey = wide(RUN_SUBKEY);
    let value = wide(RUN_VALUE_NAME);
    let mut key = Default::default();

    unsafe {
        let status = RegCreateKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            None,
            None,
            Default::default(),
            KEY_READ | KEY_WRITE,
            None,
            &mut key,
            None,
        );
        if status != ERROR_SUCCESS {
            return Err(format!("RegCreateKeyExW failed with {status:?}"));
        }

        let result = if enabled {
            let data = wide(&format!("\"{exe}\""));
            let bytes: &[u8] =
                std::slice::from_raw_parts(data.as_ptr() as *const u8, data.len() * 2);
            let status = RegSetValueExW(key, PCWSTR(value.as_ptr()), None, REG_SZ, Some(bytes));
            if status == ERROR_SUCCESS {
                Ok(())
            } else {
                Err(format!("RegSetValueExW failed with {status:?}"))
            }
        } else {
            let _ = RegDeleteValueW(key, PCWSTR(value.as_ptr()));
            Ok(())
        };

        let flush_result = if result.is_ok() {
            let status = RegFlushKey(key);
            if status == ERROR_SUCCESS {
                Ok(())
            } else {
                Err(format!("RegFlushKey failed with {status:?}"))
            }
        } else {
            Ok(())
        };

        let _ = RegCloseKey(key);
        result?;
        flush_result?;

        if enabled {
            let actual = run_key_value()
                .ok_or_else(|| "startup Run value was not readable after writing".to_string())?;
            if !run_value_matches(&actual, exe) {
                return Err("startup Run value did not match the installed executable".to_string());
            }
        } else if run_key_value().is_some() {
            return Err("startup Run value remained after disabling startup".to_string());
        }

        Ok(())
    }
}

fn run_key_value() -> Option<String> {
    let subkey = wide(RUN_SUBKEY);
    let value = wide(RUN_VALUE_NAME);
    let mut size = 0u32;
    unsafe {
        let status = RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            PCWSTR(value.as_ptr()),
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut size),
        );
        if status != ERROR_SUCCESS || size < 2 {
            return None;
        }

        let mut data = vec![0u16; (size as usize).div_ceil(2)];
        let mut bytes = size;
        let status = RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            PCWSTR(value.as_ptr()),
            RRF_RT_REG_SZ,
            None,
            Some(data.as_mut_ptr().cast()),
            Some(&mut bytes),
        );
        if status != ERROR_SUCCESS {
            return None;
        }

        let units = &data[..(bytes as usize / 2).min(data.len())];
        Some(
            String::from_utf16_lossy(units)
                .trim_end_matches('\0')
                .to_string(),
        )
    }
}

fn run_value_matches(actual: &str, exe: &str) -> bool {
    let actual = actual.trim();
    let actual = actual
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .unwrap_or(actual);
    actual.eq_ignore_ascii_case(exe)
}

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn startup_folder() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA").map(PathBuf::from)?;
    Some(
        appdata
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("Startup"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_key_counts_as_launch_on_startup() {
        assert!(launch_on_startup_is_on(true, false));
    }

    #[test]
    fn upgrade_from_enabled_logon_task_still_counts_as_on() {
        assert!(launch_on_startup_is_on(false, true));
    }

    #[test]
    fn neither_run_key_nor_legacy_task_is_off() {
        assert!(!launch_on_startup_is_on(false, false));
    }

    #[test]
    fn legacy_onlogon_task_is_detected() {
        let xml = r#"
            <Triggers><LogonTrigger><Enabled>true</Enabled></LogonTrigger></Triggers>
            <Settings><Enabled>true</Enabled></Settings>
        "#;
        assert!(legacy_logon_autostart(xml));
    }

    #[test]
    fn disabled_legacy_task_is_not_autostart() {
        let xml = r#"
            <Triggers><LogonTrigger><Enabled>true</Enabled></LogonTrigger></Triggers>
            <Settings><Enabled>false</Enabled></Settings>
        "#;
        assert!(!legacy_logon_autostart(xml));
    }

    #[test]
    fn handoff_task_has_no_logon_trigger() {
        let xml = handoff_task_xml(r"C:\Program Files\CapsLang\CapsLang.exe", r"PC\user");
        assert!(!xml.contains("LogonTrigger"));
        assert!(xml.contains("<Triggers />"));
        assert!(xml.contains("<AllowStartOnDemand>true</AllowStartOnDemand>"));
        assert!(xml.contains("<RunLevel>HighestAvailable</RunLevel>"));
        assert!(xml.contains(r"<Command>C:\Program Files\CapsLang\CapsLang.exe</Command>"));
        assert!(xml.contains(r"<UserId>PC\user</UserId>"));
        assert!(xml.contains("<Priority>4</Priority>"));
    }

    #[test]
    fn handoff_task_xml_escapes_the_exe_path() {
        let xml = handoff_task_xml(r"C:\A&B\CapsLang.exe", "user");
        assert!(xml.contains(r"<Command>C:\A&amp;B\CapsLang.exe</Command>"));
    }

    #[test]
    fn startup_task_runs_elevated_at_this_users_logon_with_startup_argument() {
        let xml = startup_task_xml(r"C:\Program Files\CapsLang\CapsLang.exe", r"PC\user");
        assert!(xml.contains("<LogonTrigger>"));
        assert!(xml.contains(r"<UserId>PC\user</UserId>"));
        assert!(xml.contains("<RunLevel>HighestAvailable</RunLevel>"));
        assert!(xml.contains("<Arguments>--startup</Arguments>"));
        assert!(xml.contains("<Priority>0</Priority>"));
        assert!(xml.contains("<ExecutionTimeLimit>PT0S</ExecutionTimeLimit>"));
        assert!(!xml.contains("Start CapsLang first"));
    }

    #[test]
    fn startup_task_xml_escapes_the_exe_path() {
        let xml = startup_task_xml(r"C:\A&B\CapsLang.exe", "user");
        assert!(xml.contains(r"<Command>C:\A&amp;B\CapsLang.exe</Command>"));
    }

    #[test]
    fn startup_argument_is_detected_only_when_present() {
        let with = vec!["CapsLang.exe".to_string(), "--startup".to_string()];
        let without = vec!["CapsLang.exe".to_string()];
        assert!(has_startup_argument(&with));
        assert!(!has_startup_argument(&without));
    }

    #[test]
    fn utf16_task_xml_without_bom_still_detects_logon_trigger() {
        let utf8 = "<LogonTrigger><Enabled>true</Enabled></LogonTrigger><Settings><Enabled>true</Enabled></Settings>";
        let mut utf16 = Vec::new();
        for unit in utf8.encode_utf16() {
            utf16.extend_from_slice(&unit.to_le_bytes());
        }
        let decoded = decode_task_xml(&utf16).unwrap();
        assert!(legacy_logon_autostart(&decoded));
    }

    #[test]
    fn run_value_matches_quoted_executable_path() {
        assert!(run_value_matches(
            r#""C:\Program Files\CapsLang\CapsLang.exe""#,
            r"C:\Program Files\CapsLang\CapsLang.exe",
        ));
    }

    #[test]
    fn run_value_rejects_a_different_executable_path() {
        assert!(!run_value_matches(
            r#""C:\Program Files\Other\CapsLang.exe""#,
            r"C:\Program Files\CapsLang\CapsLang.exe",
        ));
    }
}
