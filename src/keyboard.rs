use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};

use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    ActivateKeyboardLayout, GetKeyboardLayout, GetKeyboardLayoutList, HKL, VK_CAPITAL,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetForegroundWindow, PostMessageW, SetWindowsHookExW, INPUTLANGCHANGE_FORWARD,
    KBDLLHOOKSTRUCT, WH_KEYBOARD_LL, WM_INPUTLANGCHANGEREQUEST, WM_KEYDOWN, WM_SYSKEYDOWN,
};

/// Value of HKL_NEXT: the next input language, passed as the lParam of WM_INPUTLANGCHANGEREQUEST.
const HKL_NEXT: LPARAM = 1;

/// While false the hook passes every key through untouched.
static ENABLED: AtomicBool = AtomicBool::new(true);

/// Turns the CapsLock remap on or off; takes effect on the next key event.
pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}

/// Reports whether the CapsLock remap is on.
pub fn is_enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

/// Picks the next layout index. `None` current means the position is unknown.
pub fn next_index(len: usize, current: Option<usize>) -> Option<usize> {
    if len <= 1 {
        return None;
    }
    Some(match current {
        Some(cur) => (cur + 1) % len,
        None => 1,
    })
}

/// Installs the low-level keyboard hook on the calling thread's message loop.
pub fn install() -> bool {
    unsafe {
        let module = GetModuleHandleW(null_mut());
        !SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), module, 0).is_null()
    }
}

unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && is_enabled() {
        let info = &*(lparam as *const KBDLLHOOKSTRUCT);
        if info.vkCode == VK_CAPITAL as u32 {
            if wparam == WM_KEYDOWN as WPARAM || wparam == WM_SYSKEYDOWN as WPARAM {
                switch_language();
            }
            return 1;
        }
    }
    CallNextHookEx(null_mut(), code, wparam, lparam)
}

unsafe fn switch_language() {
    let window = GetForegroundWindow();
    if !window.is_null()
        && PostMessageW(
            window,
            WM_INPUTLANGCHANGEREQUEST,
            INPUTLANGCHANGE_FORWARD as WPARAM,
            HKL_NEXT,
        ) != 0
    {
        return;
    }

    let count = GetKeyboardLayoutList(0, null_mut());
    if count <= 0 {
        return;
    }
    let mut layouts: Vec<HKL> = vec![null_mut(); count as usize];
    GetKeyboardLayoutList(count, layouts.as_mut_ptr());
    let current = GetKeyboardLayout(0);
    let position = layouts.iter().position(|&hkl| hkl == current);
    if let Some(index) = next_index(layouts.len(), position) {
        ActivateKeyboardLayout(layouts[index], 0);
    }
}

#[cfg(test)]
mod tests {
    use super::next_index;

    #[test]
    fn keyboard_wraps_to_first_layout_at_end() {
        assert_eq!(next_index(3, Some(2)), Some(0));
    }

    #[test]
    fn keyboard_unknown_current_gives_second_layout() {
        assert_eq!(next_index(3, None), Some(1));
    }

    #[test]
    fn keyboard_single_layout_gives_none() {
        assert_eq!(next_index(1, Some(0)), None);
        assert_eq!(next_index(1, None), None);
    }

    #[test]
    fn keyboard_no_layouts_gives_none() {
        assert_eq!(next_index(0, None), None);
        assert_eq!(next_index(0, Some(0)), None);
    }
}
