use crate::handoff::{after_task_verify, after_uac, on_unelevated_start, HandoffAction};
use crate::startup::{run_task, task_exists};
use std::mem::size_of;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};
use windows::core::{HRESULT, PCWSTR};
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, SetLastError, ERROR_ALREADY_EXISTS, HANDLE, INVALID_HANDLE_VALUE,
    WIN32_ERROR,
};
use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    CreateMutexW, GetCurrentProcess, GetCurrentProcessId, OpenProcess, OpenProcessToken,
    SetPriorityClass, HIGH_PRIORITY_CLASS, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
use windows::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, MB_ICONINFORMATION, MB_OK, SW_SHOWNORMAL,
};

const MUTEX_NAME: &str = "Global\\NakornCode.CapsLang";
const INSTANCE_WAIT: Duration = Duration::from_millis(2500);
const INSTANCE_POLL: Duration = Duration::from_millis(100);

pub struct InstanceMutex(HANDLE);

impl Drop for InstanceMutex {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

pub fn is_elevated() -> bool {
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return false;
        }

        let mut elevation = TOKEN_ELEVATION::default();
        let mut returned = 0u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            Some((&mut elevation as *mut TOKEN_ELEVATION).cast()),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut returned,
        );
        let _ = CloseHandle(token);
        ok.is_ok() && elevation.TokenIsElevated != 0
    }
}

pub fn take_single_instance() -> Option<InstanceMutex> {
    let name = wide(MUTEX_NAME);
    unsafe {
        SetLastError(WIN32_ERROR(0));
        match CreateMutexW(None, true, PCWSTR(name.as_ptr())) {
            Ok(handle) if handle != INVALID_HANDLE_VALUE => {
                if GetLastError() == ERROR_ALREADY_EXISTS {
                    let _ = CloseHandle(handle);
                    None
                } else {
                    Some(InstanceMutex(handle))
                }
            }
            _ => None,
        }
    }
}

pub fn raise_to_high_priority() {
    unsafe {
        let _ = SetPriorityClass(GetCurrentProcess(), HIGH_PRIORITY_CLASS);
    }
}

pub fn hand_off_to_elevated_instance() {
    match on_unelevated_start(other_instance_running(), task_exists()) {
        HandoffAction::ExitQuietly => {}
        HandoffAction::RunTaskThenVerify => {
            let _ = run_task();
            match after_task_verify(wait_for_other_instance()) {
                HandoffAction::ExitQuietly => {}
                _ => request_uac(),
            }
        }
        HandoffAction::RequestUac => request_uac(),
        HandoffAction::ShowUacCancelled => show_uac_cancelled(),
    }
}

fn request_uac() {
    match after_uac(relaunch_elevated().is_ok()) {
        HandoffAction::ExitQuietly => {}
        HandoffAction::ShowUacCancelled => show_uac_cancelled(),
        _ => show_uac_cancelled(),
    }
}

fn wait_for_other_instance() -> bool {
    let deadline = Instant::now() + INSTANCE_WAIT;
    loop {
        if other_instance_running() {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        thread::sleep(INSTANCE_POLL);
    }
}

fn other_instance_running() -> bool {
    let current = unsafe { GetCurrentProcessId() };
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    let Ok(snapshot) = snapshot else {
        return false;
    };

    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };

    let found = unsafe {
        if Process32FirstW(snapshot, &mut entry).is_err() {
            false
        } else {
            loop {
                if entry.th32ProcessID != current
                    && is_capslang_exe(&entry.szExeFile)
                    && process_is_elevated(entry.th32ProcessID)
                {
                    break true;
                }
                if Process32NextW(snapshot, &mut entry).is_err() {
                    break false;
                }
            }
        }
    };

    unsafe {
        let _ = CloseHandle(snapshot);
    }
    found
}

fn process_is_elevated(process_id: u32) -> bool {
    unsafe {
        let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id) else {
            return false;
        };
        let mut token = HANDLE::default();
        let elevated = if OpenProcessToken(process, TOKEN_QUERY, &mut token).is_ok() {
            let mut elevation = TOKEN_ELEVATION::default();
            let mut returned = 0u32;
            let ok = GetTokenInformation(
                token,
                TokenElevation,
                Some((&mut elevation as *mut TOKEN_ELEVATION).cast()),
                size_of::<TOKEN_ELEVATION>() as u32,
                &mut returned,
            );
            let _ = CloseHandle(token);
            ok.is_ok() && elevation.TokenIsElevated != 0
        } else {
            false
        };
        let _ = CloseHandle(process);
        elevated
    }
}

fn is_capslang_exe(sz_exe_file: &[u16]) -> bool {
    let end = sz_exe_file.iter().position(|&c| c == 0).unwrap_or(sz_exe_file.len());
    let name = String::from_utf16_lossy(&sz_exe_file[..end]);
    name.eq_ignore_ascii_case("CapsLang.exe")
}

fn relaunch_elevated() -> windows::core::Result<()> {
    let exe = std::env::current_exe().map_err(|_| HRESULT(0x80004005u32 as i32))?;
    let exe_wide = wide_path(&exe);
    let verb = wide("runas");
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: PCWSTR(verb.as_ptr()),
        lpFile: PCWSTR(exe_wide.as_ptr()),
        nShow: SW_SHOWNORMAL.0 as i32,
        ..Default::default()
    };

    unsafe {
        ShellExecuteExW(&mut info)?;
    }
    Ok(())
}

fn show_uac_cancelled() {
    let title = wide("CapsLang");
    let body = wide(
        "CapsLang needs one administrator approval so it can run elevated.\r\n\r\n\
         That lets CapsLock switch languages inside elevated apps such as\r\n\
         Task Manager, and lets Windows start CapsLang later without more UAC prompts.\r\n\r\n\
         Run CapsLang again and choose Yes.",
    );
    unsafe {
        let _ = MessageBoxW(
            None,
            PCWSTR(body.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn wide_path(path: &Path) -> Vec<u16> {
    path.as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}
