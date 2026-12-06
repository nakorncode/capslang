---
id: 01
status: open
blocked_by: []
owns: [src/keyboard.rs, src/tray.rs, src/main.rs]
verify: cargo test keyboard_modifier
test_first: true
---

# Modifier plus CapsLock keeps the original action

## Goal

Holding a checked modifier with CapsLock lets Windows toggle capital letters, and the tray menu sets which of Shift, Ctrl and Alt count.

## Acceptance

- [ ] `src/keyboard.rs` has `pub fn passes_through(mask: u32, shift: bool, ctrl: bool, alt: bool) -> bool` with bit 1 for Shift, bit 2 for Ctrl, bit 4 for Alt; true when any held key has its bit set. Tests named `keyboard_modifier_*` cover each key alone checked and held, no key held, a held key whose bit is not set, and several keys held.
- [ ] `src/keyboard.rs` has `pub fn set_modifier_mask(mask: u32)` and `pub fn modifier_mask() -> u32` on an atomic that defaults to 7. On CapsLock key down the hook reads GetAsyncKeyState of VK_SHIFT, VK_CONTROL and VK_MENU; when `passes_through` is true it sets a pass flag and calls the next hook; on key up it calls the next hook and clears the flag when the flag is set, otherwise it swallows. System key messages (WM_SYSKEYDOWN, WM_SYSKEYUP) count as key down and key up.
- [ ] `src/tray.rs` has three checkable menu entries between Enabled and Exit, with ids 3, 4 and 5 and the text "Shift + CapsLock keeps CapsLock", "Ctrl + CapsLock keeps CapsLock" and "Alt + CapsLock keeps CapsLock"; choosing one flips its bit, saves value names `ShiftCapsLock`, `CtrlCapsLock` and `AltCapsLock` (1 or 0) with `settings::set`, and takes effect at once.
- [ ] `src/main.rs` builds the mask from `settings::get` (default 1 each) and calls `keyboard::set_modifier_mask` before the hook is installed.
- [ ] `cargo build --release` passes and the exe is under 300 KB.

## Notes

Only `windows-sys`. Keep the existing enabled flag behaviour. Keep code small and comment-light.

## Evidence

