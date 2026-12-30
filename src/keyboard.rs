use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    ActivateKeyboardLayout, GetAsyncKeyState, GetKeyboardLayout, GetKeyboardLayoutList, HKL,
    VK_CAPITAL, VK_CONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_MENU, VK_RMENU, VK_RSHIFT, VK_RWIN,
    VK_SHIFT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetForegroundWindow, GetGUIThreadInfo, GetMessageW, PostMessageW,
    SetWindowsHookExW, GUITHREADINFO, INPUTLANGCHANGE_FORWARD, KBDLLHOOKSTRUCT, MSG,
    WH_KEYBOARD_LL, WH_MOUSE_LL, WM_INPUTLANGCHANGEREQUEST, WM_KEYDOWN, WM_KEYUP, WM_LBUTTONUP,
    WM_SYSKEYDOWN, WM_SYSKEYUP,
};

/// Value of HKL_NEXT: the next input language, passed as the lParam of WM_INPUTLANGCHANGEREQUEST.
const HKL_NEXT: LPARAM = 1;

/// Bit values of the modifier mask.
const SHIFT_BIT: u32 = 1;
const CTRL_BIT: u32 = 2;
const ALT_BIT: u32 = 4;

/// Virtual-key codes of the Shift keys and of the Alt keys, as the low-level hook reports them.
const SHIFT_KEYS: [u32; 2] = [VK_LSHIFT as u32, VK_RSHIFT as u32];
const ALT_KEYS: [u32; 2] = [VK_LMENU as u32, VK_RMENU as u32];
/// Modifiers that turn Alt+Shift into another shortcut, also when they were pressed first.
const SPOIL_KEYS: [u32; 3] = [VK_CONTROL as u32, VK_LWIN as u32, VK_RWIN as u32];

/// While false the hook passes every key through untouched.
static ENABLED: AtomicBool = AtomicBool::new(true);

/// Set by a CapsLock key down that passed through, so its key up passes too.
static PASS: AtomicBool = AtomicBool::new(false);

/// Checked modifiers: bit 1 Shift, bit 2 Ctrl, bit 4 Alt. Defaults to all three.
static MODIFIER_MASK: AtomicU32 = AtomicU32::new(SHIFT_BIT | CTRL_BIT | ALT_BIT);

/// State of the Alt+Shift chord, touched only by the hook thread.
static CHORD: Mutex<ChordState> = Mutex::new(ChordState::new());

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

/// State of the Alt+Shift chord.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChordState {
    /// Which Shift keys are held, left then right.
    shift: [bool; 2],
    /// Which Alt keys are held, left then right.
    alt: [bool; 2],
    /// Both are held and no other key was pressed since they were both held.
    armed: bool,
    /// The chord fired or was spoiled; it starts again only after all of them are released.
    blocked: bool,
}

impl ChordState {
    /// No key held and no chord under way.
    pub const fn new() -> ChordState {
        ChordState {
            shift: [false; 2],
            alt: [false; 2],
            armed: false,
            blocked: false,
        }
    }
}

/// Brings the chord in line with the keyboard before an event is fed to it. `is_down` reports the
/// state before the event. A key up can be lost to the secure desktop (lock screen, UAC), so a held
/// key that is no longer down is forgotten. A modifier pressed while Ctrl or Win is down is spoiled.
pub fn sync_chord(state: &mut ChordState, vk: u32, down: bool, is_down: impl Fn(u32) -> bool) {
    let shift = state.shift.iter_mut().zip(SHIFT_KEYS);
    for (held, key) in shift.chain(state.alt.iter_mut().zip(ALT_KEYS)) {
        // On its own key up, a key still reads as down, so only a key down checks itself.
        if *held && (down || key != vk) && !is_down(key) {
            *held = false;
            state.armed = false;
        }
    }
    if state.shift == [false; 2] && state.alt == [false; 2] {
        state.blocked = false;
    }
    let chord_key = SHIFT_KEYS.contains(&vk) || ALT_KEYS.contains(&vk);
    if down && chord_key && SPOIL_KEYS.iter().any(|&key| is_down(key)) {
        state.armed = false;
        state.blocked = true;
    }
}

/// Feeds one key event of the low-level hook to the chord. Returns true when the chord completes: the
/// first of Alt and Shift is released while both were held and no other key was pressed in between.
/// Key repeats change nothing. The keys themselves are never changed here.
pub fn on_key_event(state: &mut ChordState, vk: u32, down: bool) -> bool {
    let shift = SHIFT_KEYS.iter().position(|&key| key == vk);
    let alt = ALT_KEYS.iter().position(|&key| key == vk);
    let held = match (shift, alt) {
        (Some(side), _) => &mut state.shift[side],
        (_, Some(side)) => &mut state.alt[side],
        _ => {
            if down && (state.shift != [false; 2] || state.alt != [false; 2]) {
                state.armed = false;
                state.blocked = true;
            }
            return false;
        }
    };
    if *held == down {
        return false;
    }
    *held = down;
    let any_shift = state.shift != [false; 2];
    let any_alt = state.alt != [false; 2];
    if down {
        if any_shift && any_alt && !state.blocked {
            state.armed = true;
        }
        return false;
    }
    let fire = state.armed;
    state.armed = false;
    if fire {
        state.blocked = true;
    }
    if !any_shift && !any_alt {
        state.blocked = false;
    }
    fire
}

/// Installs the low-level keyboard hook and the low-level mouse hook on a thread of their own, so
/// that a busy tray thread (it waits for the UAC prompt of a startup change) never delays input.
/// Only the keyboard hook is required. Without the mouse hook the click pill does not show.
pub fn install() -> bool {
    let (ready, installed) = std::sync::mpsc::channel();
    std::thread::spawn(move || unsafe {
        let module = GetModuleHandleW(null_mut());
        let ok = !SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), module, 0).is_null();
        if ok {
            SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), module, 0);
        }
        let _ = ready.send(ok);
        if ok {
            // The hooks are called while this thread waits for messages.
            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {}
        }
    });
    installed.recv().unwrap_or(false)
}

unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let info = &*(lparam as *const KBDLLHOOKSTRUCT);
        let down = wparam == WM_KEYDOWN as WPARAM || wparam == WM_SYSKEYDOWN as WPARAM;
        let up = wparam == WM_KEYUP as WPARAM || wparam == WM_SYSKEYUP as WPARAM;
        if down || up {
            let fire = {
                let mut chord = CHORD.lock().unwrap_or_else(|e| e.into_inner());
                sync_chord(&mut chord, info.vkCode, down, |vk| GetAsyncKeyState(vk as i32) < 0);
                on_key_event(&mut chord, info.vkCode, down)
            };
            if fire {
                crate::indicator::switched();
            }
        }
        if is_enabled() && info.vkCode == VK_CAPITAL as u32 {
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

/// Mouse hook: only notes a left button release, then passes the event on at once.
unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && wparam == WM_LBUTTONUP as WPARAM {
        crate::indicator::clicked();
    }
    CallNextHookEx(null_mut(), code, wparam, lparam)
}

/// The window that receives the language change: the focused control of the foreground thread, or the
/// foreground window when no control has the focus.
unsafe fn request_window() -> HWND {
    let mut info: GUITHREADINFO = std::mem::zeroed();
    info.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;
    if GetGUIThreadInfo(0, &mut info) != 0 && !info.hwndFocus.is_null() {
        return info.hwndFocus;
    }
    GetForegroundWindow()
}

unsafe fn switch_language() {
    let window = request_window();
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
    use super::{next_index, on_key_event, passes_through, sync_chord, ChordState};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        VK_CONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_RMENU, VK_RSHIFT, VK_TAB,
    };

    const LSHIFT: u32 = VK_LSHIFT as u32;
    const RSHIFT: u32 = VK_RSHIFT as u32;
    const LMENU: u32 = VK_LMENU as u32;
    const RMENU: u32 = VK_RMENU as u32;
    const TAB: u32 = VK_TAB as u32;

    fn key(state: &mut ChordState, vk: u32, down: bool) -> bool {
        on_key_event(state, vk, down)
    }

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

    #[test]
    fn chord_alt_then_shift_fires_on_first_release() {
        let mut s = ChordState::new();
        assert!(!key(&mut s, LMENU, true));
        assert!(!key(&mut s, LSHIFT, true));
        assert!(key(&mut s, LSHIFT, false));
        assert!(!key(&mut s, LMENU, false));
    }

    #[test]
    fn chord_shift_then_alt_fires_when_alt_is_released_first() {
        let mut s = ChordState::new();
        assert!(!key(&mut s, LSHIFT, true));
        assert!(!key(&mut s, LMENU, true));
        assert!(key(&mut s, LMENU, false));
        assert!(!key(&mut s, LSHIFT, false));
    }

    #[test]
    fn chord_right_side_keys_count() {
        let mut s = ChordState::new();
        assert!(!key(&mut s, RMENU, true));
        assert!(!key(&mut s, RSHIFT, true));
        assert!(key(&mut s, RMENU, false));
        assert!(!key(&mut s, RSHIFT, false));
    }

    #[test]
    fn chord_mixed_sides_count() {
        let mut s = ChordState::new();
        assert!(!key(&mut s, RSHIFT, true));
        assert!(!key(&mut s, LMENU, true));
        assert!(key(&mut s, RSHIFT, false));
    }

    #[test]
    fn chord_key_repeat_does_not_cancel_or_fire_twice() {
        let mut s = ChordState::new();
        assert!(!key(&mut s, LMENU, true));
        assert!(!key(&mut s, LSHIFT, true));
        assert!(!key(&mut s, LSHIFT, true));
        assert!(!key(&mut s, LMENU, true));
        assert!(key(&mut s, LSHIFT, false));
        assert!(!key(&mut s, LSHIFT, false));
        assert!(!key(&mut s, LMENU, false));
    }

    #[test]
    fn chord_other_key_between_does_not_fire() {
        let mut s = ChordState::new();
        assert!(!key(&mut s, LMENU, true));
        assert!(!key(&mut s, LSHIFT, true));
        assert!(!key(&mut s, TAB, true));
        assert!(!key(&mut s, TAB, false));
        assert!(!key(&mut s, LSHIFT, false));
        assert!(!key(&mut s, LMENU, false));
    }

    #[test]
    fn chord_other_key_after_first_modifier_does_not_fire() {
        let mut s = ChordState::new();
        assert!(!key(&mut s, LMENU, true));
        assert!(!key(&mut s, TAB, true));
        assert!(!key(&mut s, LSHIFT, true));
        assert!(!key(&mut s, LSHIFT, false));
        assert!(!key(&mut s, LMENU, false));
    }

    #[test]
    fn chord_alt_alone_does_not_fire() {
        let mut s = ChordState::new();
        assert!(!key(&mut s, LMENU, true));
        assert!(!key(&mut s, LMENU, false));
    }

    #[test]
    fn chord_shift_alone_does_not_fire() {
        let mut s = ChordState::new();
        assert!(!key(&mut s, LSHIFT, true));
        assert!(!key(&mut s, LSHIFT, false));
    }

    #[test]
    fn chord_fires_once_per_chord() {
        let mut s = ChordState::new();
        assert!(!key(&mut s, LMENU, true));
        assert!(!key(&mut s, LSHIFT, true));
        assert!(key(&mut s, LSHIFT, false));
        assert!(!key(&mut s, LSHIFT, true));
        assert!(!key(&mut s, LSHIFT, false));
        assert!(!key(&mut s, LMENU, false));
    }

    /// Feeds an event as the hook does, with `before` as the keys down ahead of it.
    fn hooked(state: &mut ChordState, vk: u32, down: bool, before: &[u32]) -> bool {
        sync_chord(state, vk, down, |key| before.contains(&key));
        on_key_event(state, vk, down)
    }

    #[test]
    fn chord_lost_key_ups_are_forgotten() {
        let mut s = ChordState::new();
        assert!(!hooked(&mut s, LMENU, true, &[]));
        assert!(!hooked(&mut s, LSHIFT, true, &[LMENU]));
        // Both are released on the secure desktop, then Shift alone is tapped.
        assert!(!hooked(&mut s, LSHIFT, true, &[]));
        assert!(!hooked(&mut s, LSHIFT, false, &[LSHIFT]));
        assert_eq!(s, ChordState::new());
    }

    #[test]
    fn chord_works_at_once_after_a_lost_key_up() {
        let mut s = ChordState::new();
        assert!(!hooked(&mut s, LMENU, true, &[]));
        assert!(!hooked(&mut s, TAB, true, &[LMENU]));
        assert!(!hooked(&mut s, LMENU, true, &[]));
        assert!(!hooked(&mut s, LSHIFT, true, &[LMENU]));
        assert!(hooked(&mut s, LSHIFT, false, &[LMENU, LSHIFT]));
    }

    #[test]
    fn chord_with_ctrl_or_win_held_first_does_not_fire() {
        for other in [VK_CONTROL as u32, VK_LWIN as u32] {
            let mut s = ChordState::new();
            assert!(!hooked(&mut s, LMENU, true, &[other]));
            assert!(!hooked(&mut s, LSHIFT, true, &[other, LMENU]));
            assert!(!hooked(&mut s, LSHIFT, false, &[other, LMENU, LSHIFT]));
            assert!(!hooked(&mut s, LMENU, false, &[other, LMENU]));
        }
    }

    #[test]
    fn chord_second_shift_stays_held_when_the_first_is_released() {
        let mut s = ChordState::new();
        assert!(!key(&mut s, LSHIFT, true));
        assert!(!key(&mut s, RSHIFT, true));
        assert!(!key(&mut s, LSHIFT, false));
        assert!(!key(&mut s, LMENU, true));
        assert!(key(&mut s, LMENU, false));
    }

    #[test]
    fn chord_resets_after_all_released() {
        let mut s = ChordState::new();
        assert!(!key(&mut s, LMENU, true));
        assert!(!key(&mut s, LSHIFT, true));
        assert!(key(&mut s, LSHIFT, false));
        assert!(!key(&mut s, LMENU, false));
        assert!(!key(&mut s, LMENU, true));
        assert!(!key(&mut s, LSHIFT, true));
        assert!(key(&mut s, LMENU, false));
        assert!(!key(&mut s, LSHIFT, false));
    }
}
