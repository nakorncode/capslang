---
id: 01
status: done
blocked_by: []
owns: [Cargo.toml, src/settings.rs, src/keyboard.rs, src/tray.rs, src/main.rs]
verify: cargo test settings
test_first: true
---

# Enabled toggle in the tray menu with a saved value

## Goal

The tray menu has a checkable Enabled entry that switches the remap on and off and remembers the choice across restarts.

## Acceptance

- [x] `src/settings.rs` has `pub fn get(name: &str, default: u32) -> u32` and `pub fn set(name: &str, value: u32)` reading and writing a DWORD under `HKEY_CURRENT_USER\Software\CapsLang`; a missing key or value returns the default. Tests named `settings_*` prove a round trip (use a value name starting `Test`) and that a missing name returns the default.
- [x] `src/keyboard.rs` has `pub fn set_enabled(on: bool)` backed by an atomic flag that defaults to true; the hook passes every key through to the next hook while the flag is false.
- [x] `src/tray.rs` shows a menu entry "Enabled" above Exit, checked when enabled; choosing it flips the flag, saves value name `Enabled` (1 or 0) with `settings::set`, and takes effect at once.
- [x] `src/main.rs` reads `settings::get("Enabled", 1)` and calls `keyboard::set_enabled` before installing the hook.
- [x] `cargo build --release` passes and the exe is under 300 KB.

## Notes

Only `windows-sys`; add the Registry feature to Cargo.toml. Keep the tray menu state in the tray module (read the flag from the keyboard module when building the menu). Keep code small and comment-light.

## Evidence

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

