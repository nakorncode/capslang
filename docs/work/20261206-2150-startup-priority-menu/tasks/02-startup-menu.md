---
id: 02
status: done
blocked_by: [01]
owns: [src/startup.rs, src/tray.rs, src/main.rs]
verify: cargo build --release
test_first: false
---

# Start with Windows submenu and apply

## Goal

The tray menu has a "Start with Windows" submenu that applies and saves a level, asking for elevation only when a scheduled task must be created or removed.

## Acceptance

- [x] `src/startup.rs` has `pub fn apply(level: Level) -> bool`: it resolves the running executable path (GetModuleFileNameW); it first removes the other mechanisms (clear the Run key; delete the task only when it exists, which `schtasks /Query /TN CapsLang` tells with exit code 0); for Low it calls `set_run_key`; for High or Highest it writes `task_xml` to a UTF-16 file with a byte-order mark in the temp folder and runs the task tool with `create_args`; for Off nothing more is added. A task create or delete runs through `ShellExecuteExW` with the verb `runas`, hidden window, and waits for the exit code; a cancelled prompt or a non-zero exit returns false and leaves the previous state as it was where possible. The `#![allow(dead_code)]` is removed.
- [x] `src/tray.rs` adds a popup submenu "Start with Windows" between the modifier entries and Exit, with radio entries Off, Low, High, Highest (ids 6 to 9), the saved level marked with `CheckMenuRadioItem`; choosing one calls `startup::apply`, and only on success saves value name `Startup` with `settings::set` (`Level::number`).
- [x] `cargo build --release` passes with no warnings and the exe is under 300 KB.

## Notes

Only `windows-sys`; add Shell and other features as needed to Cargo.toml (you may edit it for features only and say so). The level shown at menu build time comes from `settings::get("Startup", 0)`. Keep code small and comment-light.

## Evidence

```text
$ cargo build --release
    Finished `release` profile [optimized] target(s) in 0.01s
exit 0
```

