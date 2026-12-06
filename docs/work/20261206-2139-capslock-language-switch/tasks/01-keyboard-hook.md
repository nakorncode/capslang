---
id: 01
status: open
blocked_by: []
owns: [Cargo.toml, Cargo.lock, .gitignore, src/main.rs, src/keyboard.rs]
verify: cargo test keyboard
test_first: true
---

# Keyboard hook and layout cycling

## Goal

A Rust binary crate exists whose low-level keyboard hook swallows CapsLock and changes the input language, running in a bare message loop with no tray yet.

## Acceptance

- [ ] `Cargo.toml` names the package `capslang`, the binary `CapsLang`, edition 2021, depends only on `windows-sys`, and has the size-optimized release profile (opt-level z, lto, one codegen unit, strip, panic abort).
- [ ] `.gitignore` also ignores `target/`, keeping the existing lines.
- [ ] `src/keyboard.rs` has `pub fn next_index(len: usize, current: Option<usize>) -> Option<usize>`: `len` 0 or 1 gives `None`; a known current position gives the next one, wrapping to 0 at the end; `None` current gives `Some(1)`. Unit tests cover wrap at the end (3 layouts, current 2 gives 0), unknown current (3 layouts gives 1), one layout and none.
- [ ] `src/keyboard.rs` has `pub fn install() -> bool` that installs a WH_KEYBOARD_LL hook; the hook swallows key down and key up of VK_CAPITAL and, on key down, switches the language: post WM_INPUTLANGCHANGEREQUEST with the forward flag and the next-layout value to the foreground window, and when there is no foreground window or the post fails, activate the next layout from GetKeyboardLayoutList using `next_index`.
- [ ] `src/main.rs` is windows subsystem, installs the hook and runs a GetMessageW loop until quit.

## Notes

Use only `windows-sys` (add the Win32 features that are needed). Keep the code small and comment-light. Do not add other dependencies. The hook must call the next hook for every other key. Run one test file at a time and send output to a file.

## Evidence

