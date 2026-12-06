---
id: 01
status: done
blocked_by: []
owns: [src/keyboard.rs, src/tray.rs, src/main.rs]
verify: cargo test keyboard_modifier
test_first: true
---

# Modifier plus CapsLock keeps the original action

## Goal

Holding a checked modifier with CapsLock lets Windows toggle capital letters, and the tray menu sets which of Shift, Ctrl and Alt count.

## Acceptance

- [x] `src/keyboard.rs` has `pub fn passes_through(mask: u32, shift: bool, ctrl: bool, alt: bool) -> bool` with bit 1 for Shift, bit 2 for Ctrl, bit 4 for Alt; true when any held key has its bit set. Tests named `keyboard_modifier_*` cover each key alone checked and held, no key held, a held key whose bit is not set, and several keys held.
- [x] `src/keyboard.rs` has `pub fn set_modifier_mask(mask: u32)` and `pub fn modifier_mask() -> u32` on an atomic that defaults to 7. On CapsLock key down the hook reads GetAsyncKeyState of VK_SHIFT, VK_CONTROL and VK_MENU; when `passes_through` is true it sets a pass flag and calls the next hook; on key up it calls the next hook and clears the flag when the flag is set, otherwise it swallows. System key messages (WM_SYSKEYDOWN, WM_SYSKEYUP) count as key down and key up.
- [x] `src/tray.rs` has three checkable menu entries between Enabled and Exit, with ids 3, 4 and 5 and the text "Shift + CapsLock keeps CapsLock", "Ctrl + CapsLock keeps CapsLock" and "Alt + CapsLock keeps CapsLock"; choosing one flips its bit, saves value names `ShiftCapsLock`, `CtrlCapsLock` and `AltCapsLock` (1 or 0) with `settings::set`, and takes effect at once.
- [x] `src/main.rs` builds the mask from `settings::get` (default 1 each) and calls `keyboard::set_modifier_mask` before the hook is installed.
- [x] `cargo build --release` passes and the exe is under 300 KB.

## Notes

Only `windows-sys`. Keep the existing enabled flag behaviour. Keep code small and comment-light.

## Evidence

```text
$ cargo test keyboard_modifier

running 6 tests
test keyboard::tests::keyboard_modifier_no_key_held_does_not_pass ... ok
test keyboard::tests::keyboard_modifier_ctrl_checked_and_held_passes ... FAILED
test keyboard::tests::keyboard_modifier_held_key_not_checked_does_not_pass ... ok
test keyboard::tests::keyboard_modifier_alt_checked_and_held_passes ... FAILED
test keyboard::tests::keyboard_modifier_shift_checked_and_held_passes ... FAILED
test keyboard::tests::keyboard_modifier_several_keys_held_passes_when_one_checked ... FAILED

failures:

---- keyboard::tests::keyboard_modifier_ctrl_checked_and_held_passes stdout ----

thread 'keyboard::tests::keyboard_modifier_ctrl_checked_and_held_passes' (17292) panicked at src\keyboard.rs:104:9:
assertion failed: passes_through(2, false, true, false)

---- keyboard::tests::keyboard_modifier_alt_checked_and_held_passes stdout ----

thread 'keyboard::tests::keyboard_modifier_alt_checked_and_held_passes' (25960) panicked at src\keyboard.rs:109:9:
assertion failed: passes_through(4, false, false, true)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- keyboard::tests::keyboard_modifier_shift_checked_and_held_passes stdout ----

thread 'keyboard::tests::keyboard_modifier_shift_checked_and_held_passes' (25440) panicked at src\keyboard.rs:99:9:
assertion failed: passes_through(1, true, false, false)

---- keyboard::tests::keyboard_modifier_several_keys_held_passes_when_one_checked stdout ----

thread 'keyboard::tests::keyboard_modifier_several_keys_held_passes_when_one_checked' (16488) panicked at src\keyboard.rs:124:9:
assertion failed: passes_through(1, true, true, false)


failures:
    keyboard::tests::keyboard_modifier_alt_checked_and_held_passes
    keyboard::tests::keyboard_modifier_ctrl_checked_and_held_passes
    keyboard::tests::keyboard_modifier_several_keys_held_passes_when_one_checked
    keyboard::tests::keyboard_modifier_shift_checked_and_held_passes

test result: FAILED. 2 passed; 4 failed; 0 ignored; 0 measured; 6 filtered out; finished in 0.00s

   Compiling windows-link v0.101.0
   Compiling windows-sys v0.101.0
   Compiling capslang v0.1.0 (G:\NakornCode\git\capslang\.loom\worktrees\20261206-2147-modifier-capslock-passthrough)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 3.20s
     Running unittests src\main.rs (target\debug\deps\CapsLang-e0eb40b994a3a606.exe)
error: test failed, to rerun pass `--bin CapsLang`
exit 101
```

```text
$ cargo test keyboard_modifier

running 6 tests
test keyboard::tests::keyboard_modifier_alt_checked_and_held_passes ... ok
test keyboard::tests::keyboard_modifier_ctrl_checked_and_held_passes ... ok
test keyboard::tests::keyboard_modifier_held_key_not_checked_does_not_pass ... ok
test keyboard::tests::keyboard_modifier_shift_checked_and_held_passes ... ok
test keyboard::tests::keyboard_modifier_no_key_held_does_not_pass ... ok
test keyboard::tests::keyboard_modifier_several_keys_held_passes_when_one_checked ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 6 filtered out; finished in 0.00s

   Compiling capslang v0.1.0 (G:\NakornCode\git\capslang\.loom\worktrees\20261206-2147-modifier-capslock-passthrough)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.36s
     Running unittests src\main.rs (target\debug\deps\CapsLang-e0eb40b994a3a606.exe)
exit 0
```

