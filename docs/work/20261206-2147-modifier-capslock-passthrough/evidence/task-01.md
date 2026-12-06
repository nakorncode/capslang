# Evidence of task 01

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
