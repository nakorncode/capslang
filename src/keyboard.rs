use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    ActivateKeyboardLayout, GetAsyncKeyState, GetKeyboardLayout, GetKeyboardLayoutList, HKL,
    VK_CAPITAL, VK_CONTROL, VK_MENU, VK_SHIFT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetForegroundWindow, PostMessageW, SetWindowsHookExW, INPUTLANGCHANGE_FORWARD,
    KBDLLHOOKSTRUCT, WH_KEYBOARD_LL, WM_INPUTLANGCHANGEREQUEST, WM_KEYDOWN, WM_KEYUP,
    WM_SYSKEYDOWN, WM_SYSKEYUP,
};

/// Value of HKL_NEXT: the next input language, passed as the lParam of WM_INPUTLANGCHANGEREQUEST.
const HKL_NEXT: LPARAM = 1;

/// Bit values of the modifier mask.
const SHIFT_BIT: u32 = 1;
const CTRL_BIT: u32 = 2;
const ALT_BIT: u32 = 4;

/// While false the hook passes every key through untouched.
static ENABLED: AtomicBool = AtomicBool::new(true);

/// Set by a CapsLock key down that passed through, so its key up passes too.
static PASS: AtomicBool = AtomicBool::new(false);

/// Checked modifiers: bit 1 Shift, bit 2 Ctrl, bit 4 Alt. Defaults to all three.
static MODIFIER_MASK: AtomicU32 = AtomicU32::new(SHIFT_BIT | CTRL_BIT | ALT_BIT);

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

/// Sets which modifiers keep the original CapsLock action; takes effect on the next key event.
pub fn set_modifier_mask(mask: u32) {
    MODIFIER_MASK.store(mask, Ordering::Relaxed);
}

/// Reports the checked modifiers as a bit mask.
pub fn modifier_mask() -> u32 {
    MODIFIER_MASK.load(Ordering::Relaxed)
}

/// Decides whether a CapsLock press passes through: a held key whose bit is set in `mask`.
pub fn passes_through(mask: u32, shift: bool, ctrl: bool, alt: bool) -> bool {
    let held = (shift as u32 * SHIFT_BIT) | (ctrl as u32 * CTRL_BIT) | (alt as u32 * ALT_BIT);
    mask & held != 0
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
            let down = wparam == WM_KEYDOWN as WPARAM || wparam == WM_SYSKEYDOWN as WPARAM;
            let up = wparam == WM_KEYUP as WPARAM || wparam == WM_SYSKEYUP as WPARAM;
            if down {
                let held = |vk: u16| GetAsyncKeyState(vk as i32) < 0;
                let pass = passes_through(
                    modifier_mask(),
                    held(VK_SHIFT),
                    held(VK_CONTROL),
                    held(VK_MENU),
                );
                PASS.store(pass, Ordering::Relaxed);
                if pass {
                    return CallNextHookEx(null_mut(), code, wparam, lparam);
                }
                switch_language();
                crate::indicator::switched();
            } else if up && PASS.swap(false, Ordering::Relaxed) {
                return CallNextHookEx(null_mut(), code, wparam, lparam);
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
    use super::{next_index, passes_through};

    #[test]
    fn keyboard_modifier_shift_checked_and_held_passes() {
        assert!(passes_through(1, true, false, false));
    }

    #[test]
    fn keyboard_modifier_ctrl_checked_and_held_passes() {
        assert!(passes_through(2, false, true, false));
    }

    #[test]
    fn keyboard_modifier_alt_checked_and_held_passes() {
        assert!(passes_through(4, false, false, true));
    }

    #[test]
    fn keyboard_modifier_no_key_held_does_not_pass() {
        assert!(!passes_through(7, false, false, false));
    }

    #[test]
    fn keyboard_modifier_held_key_not_checked_does_not_pass() {
        assert!(!passes_through(6, true, false, false));
    }

    #[test]
    fn keyboard_modifier_several_keys_held_passes_when_one_checked() {
        assert!(passes_through(1, true, true, false));
        assert!(passes_through(7, true, true, true));
    }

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
