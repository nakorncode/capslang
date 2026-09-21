use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::{
    AttachThreadInput, GetCurrentProcessId, GetCurrentThreadId,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    keybd_event, ActivateKeyboardLayout, GetAsyncKeyState, GetKeyState, GetKeyboardLayout,
    GetKeyboardLayoutList, ACTIVATE_KEYBOARD_LAYOUT_FLAGS, HKL, KEYEVENTF_EXTENDEDKEY,
    KEYEVENTF_KEYUP, KLF_ACTIVATE, VK_CAPITAL, VK_MENU,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetClassNameW, GetForegroundWindow, GetWindowThreadProcessId, PostMessageW,
    SetWindowsHookExW, HC_ACTION, KBDLLHOOKSTRUCT, WH_KEYBOARD_LL, WM_INPUTLANGCHANGEREQUEST,
    WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

const HKL_NEXT: isize = 1;
const INPUTLANGCHANGE_FORWARD: usize = 2;

static ENABLED: AtomicBool = AtomicBool::new(true);

pub fn install(enabled: bool) {
    ENABLED.store(enabled, Ordering::Relaxed);
    unsafe {
        let _ = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), None, 0);
    }
}

pub fn set_enabled(enabled: bool) {
    ENABLED.store(enabled, Ordering::Relaxed);
}

pub fn force_caps_lock_off() {
    if is_caps_lock_on() {
        toggle_caps_lock();
    }
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code != HC_ACTION as i32 {
        return CallNextHookEx(None, code, wparam, lparam);
    }

    if !ENABLED.load(Ordering::Relaxed) {
        return CallNextHookEx(None, code, wparam, lparam);
    }

    let event = *(lparam.0 as *const KBDLLHOOKSTRUCT);
    if event.vkCode != VK_CAPITAL.0 as u32 {
        return CallNextHookEx(None, code, wparam, lparam);
    }

    let message = wparam.0 as u32;
    if message == WM_KEYDOWN || message == WM_SYSKEYDOWN {
        if key_down(VK_MENU.0 as i32) {
            toggle_caps_lock();
        } else {
            force_caps_lock_off();
            switch_input_language();
        }
    }

    if matches!(message, WM_KEYDOWN | WM_KEYUP | WM_SYSKEYDOWN | WM_SYSKEYUP) {
        return LRESULT(1);
    }

    CallNextHookEx(None, code, wparam, lparam)
}

fn key_down(vkey: i32) -> bool {
    unsafe { GetAsyncKeyState(vkey) < 0 }
}

fn is_caps_lock_on() -> bool {
    unsafe { GetKeyState(VK_CAPITAL.0 as i32) & 1 != 0 }
}

fn toggle_caps_lock() {
    unsafe {
        keybd_event(VK_CAPITAL.0 as u8, 0x45, KEYEVENTF_EXTENDEDKEY, 0);
        keybd_event(
            VK_CAPITAL.0 as u8,
            0x45,
            KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP,
            0,
        );
    }
}

fn switch_input_language() {
    let foreground = unsafe { GetForegroundWindow() };
    if foreground.is_invalid() {
        activate_next_keyboard_layout(0);
        return;
    }

    let mut process_id = 0u32;
    let thread_id = unsafe { GetWindowThreadProcessId(foreground, Some(&mut process_id)) };

    // Taskbar / desktop / our own HWND often ignore WM_INPUTLANGCHANGEREQUEST.
    if process_id == unsafe { GetCurrentProcessId() } || is_shell_window(foreground) {
        activate_next_keyboard_layout(thread_id);
        return;
    }

    let posted = unsafe {
        PostMessageW(
            Some(foreground),
            WM_INPUTLANGCHANGEREQUEST,
            WPARAM(INPUTLANGCHANGE_FORWARD),
            LPARAM(HKL_NEXT),
        )
    };

    if posted.is_err() {
        activate_next_keyboard_layout(thread_id);
    }
}

fn is_shell_window(hwnd: HWND) -> bool {
    let mut class = [0u16; 256];
    let len = unsafe { GetClassNameW(hwnd, &mut class) };
    if len == 0 {
        return false;
    }

    let class = String::from_utf16_lossy(&class[..len as usize]);
    matches!(
        class.as_str(),
        "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "Progman"
            | "WorkerW"
            | "NotifyIconOverflowWindow"
            | "DV2ControlHost"
            | "Windows.UI.Core.CoreWindow"
    )
}

fn activate_next_keyboard_layout(thread_id: u32) {
    let Some(next) = next_layout(thread_id) else {
        return;
    };

    let current_thread = unsafe { GetCurrentThreadId() };
    let attached = thread_id != 0
        && thread_id != current_thread
        && unsafe { AttachThreadInput(current_thread, thread_id, true).as_bool() };

    let _ = unsafe { ActivateKeyboardLayout(next, ACTIVATE_KEYBOARD_LAYOUT_FLAGS(KLF_ACTIVATE.0)) };

    if attached {
        let _ = unsafe { AttachThreadInput(current_thread, thread_id, false) };
    }

    // Also ask the focused shell window to adopt the concrete HKL when possible.
    let foreground = unsafe { GetForegroundWindow() };
    if !foreground.is_invalid() {
        let _ = unsafe {
            PostMessageW(
                Some(foreground),
                WM_INPUTLANGCHANGEREQUEST,
                WPARAM(0),
                LPARAM(next.0 as isize),
            )
        };
    }
}

fn next_layout(thread_id: u32) -> Option<HKL> {
    let count = unsafe { GetKeyboardLayoutList(None) };
    if count <= 1 {
        return None;
    }

    let mut layouts = vec![HKL::default(); count as usize];
    let loaded = unsafe { GetKeyboardLayoutList(Some(&mut layouts)) };
    if loaded <= 1 {
        return None;
    }

    let current = unsafe { GetKeyboardLayout(thread_id) };
    let index = layouts
        .iter()
        .position(|layout| *layout == current)
        .unwrap_or(0);
    Some(layouts[(index + 1) % loaded as usize])
}
