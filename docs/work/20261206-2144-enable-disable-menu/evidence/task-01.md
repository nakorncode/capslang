# Evidence of task 01

```text
$ cargo test settings

running 2 tests
test settings::tests::settings_missing_name_returns_default ... ok
test settings::tests::settings_round_trip_returns_written_value ... FAILED

failures:

---- settings::tests::settings_round_trip_returns_written_value stdout ----

thread 'settings::tests::settings_round_trip_returns_written_value' (22572) panicked at src\settings.rs:16:9:
assertion `left == right` failed
  left: 0
 right: 7
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    settings::tests::settings_round_trip_returns_written_value

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.00s

   Compiling windows-link v0.101.0
   Compiling windows-sys v0.101.0
   Compiling capslang v0.1.0 (G:\NakornCode\git\capslang\.loom\worktrees\20261206-2144-enable-disable-menu)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 2.79s
     Running unittests src\main.rs (target\debug\deps\CapsLang-e0eb40b994a3a606.exe)
error: test failed, to rerun pass `--bin CapsLang`
exit 101
```

```text
$ cargo test settings

running 2 tests
test settings::tests::settings_missing_name_returns_default ... ok
test settings::tests::settings_round_trip_returns_written_value ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.00s

   Compiling capslang v0.1.0 (G:\NakornCode\git\capslang\.loom\worktrees\20261206-2144-enable-disable-menu)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.27s
     Running unittests src\main.rs (target\debug\deps\CapsLang-e0eb40b994a3a606.exe)
exit 0
```
