---
id: 01
status: done
blocked_by: []
owns: [Cargo.toml, Cargo.lock, .gitignore, src/main.rs, src/keyboard.rs]
verify: cargo test keyboard
test_first: true
---

# Keyboard hook and layout cycling

## Goal

A Rust binary crate exists whose low-level keyboard hook swallows CapsLock and changes the input language, running in a bare message loop with no tray yet.

## Acceptance

- [x] `Cargo.toml` names the package `capslang`, the binary `CapsLang`, edition 2021, depends only on `windows-sys`, and has the size-optimized release profile (opt-level z, lto, one codegen unit, strip, panic abort).
- [x] `.gitignore` also ignores `target/`, keeping the existing lines.
- [x] `src/keyboard.rs` has `pub fn next_index(len: usize, current: Option<usize>) -> Option<usize>`: `len` 0 or 1 gives `None`; a known current position gives the next one, wrapping to 0 at the end; `None` current gives `Some(1)`. Unit tests cover wrap at the end (3 layouts, current 2 gives 0), unknown current (3 layouts gives 1), one layout and none.
- [x] `src/keyboard.rs` has `pub fn install() -> bool` that installs a WH_KEYBOARD_LL hook; the hook swallows key down and key up of VK_CAPITAL and, on key down, switches the language: post WM_INPUTLANGCHANGEREQUEST with the forward flag and the next-layout value to the foreground window, and when there is no foreground window or the post fails, activate the next layout from GetKeyboardLayoutList using `next_index`.
- [x] `src/main.rs` is windows subsystem, installs the hook and runs a GetMessageW loop until quit.

## Notes

Use only `windows-sys` (add the Win32 features that are needed). Keep the code small and comment-light. Do not add other dependencies. The hook must call the next hook for every other key. Run one test file at a time and send output to a file.

## Evidence

```text
$ cargo test keyboard

running 4 tests
test keyboard::tests::keyboard_single_layout_gives_none ... ok
test keyboard::tests::keyboard_no_layouts_gives_none ... ok
test keyboard::tests::keyboard_wraps_to_first_layout_at_end ... FAILED
test keyboard::tests::keyboard_unknown_current_gives_second_layout ... FAILED

failures:

---- keyboard::tests::keyboard_wraps_to_first_layout_at_end stdout ----

thread 'keyboard::tests::keyboard_wraps_to_first_layout_at_end' (24472) panicked at src\keyboard.rs:75:9:
assertion `left == right` failed
  left: None
 right: Some(0)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- keyboard::tests::keyboard_unknown_current_gives_second_layout stdout ----

thread 'keyboard::tests::keyboard_unknown_current_gives_second_layout' (8180) panicked at src\keyboard.rs:80:9:
assertion `left == right` failed
  left: None
 right: Some(1)


failures:
    keyboard::tests::keyboard_unknown_current_gives_second_layout
    keyboard::tests::keyboard_wraps_to_first_layout_at_end

test result: FAILED. 2 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Compiling windows-sys v0.101.0
   Compiling capslang v0.1.0 (G:\NakornCode\git\capslang\.loom\worktrees\20261206-2139-capslock-language-switch)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.88s
     Running unittests src\main.rs (target\debug\deps\CapsLang-f6963640c329f2b6.exe)
error: test failed, to rerun pass `--bin CapsLang`
exit 101
```

```text
$ cargo test keyboard

running 4 tests
test keyboard::tests::keyboard_no_layouts_gives_none ... ok
test keyboard::tests::keyboard_single_layout_gives_none ... ok
test keyboard::tests::keyboard_unknown_current_gives_second_layout ... ok
test keyboard::tests::keyboard_wraps_to_first_layout_at_end ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Compiling capslang v0.1.0 (G:\NakornCode\git\capslang\.loom\worktrees\20261206-2139-capslock-language-switch)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.36s
     Running unittests src\main.rs (target\debug\deps\CapsLang-f6963640c329f2b6.exe)
exit 0
```

