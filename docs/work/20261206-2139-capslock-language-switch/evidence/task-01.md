# Evidence of task 01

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
