---
id: 01
status: done
blocked_by: []
owns: [Cargo.toml, src/startup.rs, src/main.rs]
verify: cargo test startup_
test_first: true
---

# Startup builders and the Run key

## Goal

A startup module exists with pure builders for the task XML and the task tool arguments, and functions to write and remove the Run key value.

## Acceptance

- [x] `src/startup.rs` has `pub enum Level { Off, Low, High, Highest }` with `pub fn from_number(n: u32) -> Level` (unknown gives Off) and `pub fn number(self) -> u32` (0 to 3).
- [x] `pub fn task_xml(level: Level, exe: &str) -> String` returns a Task Scheduler XML document with a LogonTrigger, the quoted executable as the action command, `ExecutionTimeLimit` PT0S, `DisallowStartIfOnBatteries` false, `StopIfGoingOnBatteries` false, `MultipleInstancesPolicy` IgnoreNew; for High: `RunLevel` LeastPrivilege and `Priority` 2; for Highest: `RunLevel` HighestAvailable and `Priority` 1. Tests `startup_task_xml_*` prove those for both levels and that the exe path is XML-escaped.
- [x] `pub fn create_args(xml_path: &str) -> String` returns `/Create /TN CapsLang /XML "<path>" /F` and `pub fn delete_args() -> String` returns `/Delete /TN CapsLang /F`; tests `startup_args_*` prove both.
- [x] `pub fn set_run_key(exe: &str)` writes a REG_SZ value `CapsLang` (the exe path in double quotes) under `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`, and `pub fn clear_run_key()` deletes it, ignoring a missing value; `pub fn has_run_key() -> bool`. A test `startup_run_key_round_trip` is NOT allowed (it would change the real startup entries).
- [x] `src/main.rs` declares `mod startup;`; unused items are marked with a module-level `#![allow(dead_code)]` in `src/startup.rs` until the next task uses them.

## Notes

Only `windows-sys`; add Registry features as needed. Keep code small and comment-light.

## Evidence

```text
$ cargo test startup_
   Compiling windows-link v0.101.0
   Compiling windows-sys v0.101.0
   Compiling capslang v0.1.0 (G:\NakornCode\git\capslang\.loom\worktrees\20261206-2150-startup-priority-menu)
error[E0599]: no method named `number` found for enum `startup::Level` in the current scope
  --> src\startup.rs:52:39
   |
 4 | pub enum Level {
   | -------------- method `number` not found for this enum
...
52 |             assert_eq!(from_number(n).number(), n);
   |                                       ^^^^^^ method not found in `startup::Level`

For more information about this error, try `rustc --explain E0599`.
error: could not compile `capslang` (bin "CapsLang" test) due to 1 previous error
exit 101
```

```text
$ cargo test startup_

running 7 tests
test startup::tests::startup_level_from_number_maps_known_and_unknown ... FAILED
test startup::tests::startup_task_xml_high_uses_least_privilege_and_priority_2 ... FAILED
test startup::tests::startup_args_create_points_at_xml_file ... FAILED
test startup::tests::startup_task_xml_highest_uses_highest_available_and_priority_1 ... FAILED
test startup::tests::startup_args_delete_names_task ... FAILED
test startup::tests::startup_level_number_round_trips ... FAILED
test startup::tests::startup_task_xml_escapes_exe_path ... FAILED

failures:

---- startup::tests::startup_level_from_number_maps_known_and_unknown stdout ----

thread 'startup::tests::startup_level_from_number_maps_known_and_unknown' (9904) panicked at src\startup.rs:12:5:
not implemented

---- startup::tests::startup_task_xml_high_uses_least_privilege_and_priority_2 stdout ----

thread 'startup::tests::startup_task_xml_high_uses_least_privilege_and_priority_2' (23064) panicked at src\startup.rs:22:5:
not implemented

---- startup::tests::startup_args_create_points_at_xml_file stdout ----

thread 'startup::tests::startup_args_create_points_at_xml_file' (4624) panicked at src\startup.rs:26:5:
not implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- startup::tests::startup_task_xml_highest_uses_highest_available_and_priority_1 stdout ----

thread 'startup::tests::startup_task_xml_highest_uses_highest_available_and_priority_1' (23652) panicked at src\startup.rs:22:5:
not implemented

---- startup::tests::startup_args_delete_names_task stdout ----

thread 'startup::tests::startup_args_delete_names_task' (9636) panicked at src\startup.rs:30:5:
not implemented

---- startup::tests::startup_level_number_round_trips stdout ----

thread 'startup::tests::startup_level_number_round_trips' (23364) panicked at src\startup.rs:12:5:
not implemented

---- startup::tests::startup_task_xml_escapes_exe_path stdout ----

thread 'startup::tests::startup_task_xml_escapes_exe_path' (6180) panicked at src\startup.rs:22:5:
not implemented


failures:
    startup::tests::startup_args_create_points_at_xml_file
    startup::tests::startup_args_delete_names_task
    startup::tests::startup_level_from_number_maps_known_and_unknown
    startup::tests::startup_level_number_round_trips
    startup::tests::startup_task_xml_escapes_exe_path
    startup::tests::startup_task_xml_high_uses_least_privilege_and_priority_2
    startup::tests::startup_task_xml_highest_uses_highest_available_and_priority_1

test result: FAILED. 0 passed; 7 failed; 0 ignored; 0 measured; 12 filtered out; finished in 0.00s

   Compiling capslang v0.1.0 (G:\NakornCode\git\capslang\.loom\worktrees\20261206-2150-startup-priority-menu)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.33s
     Running unittests src\main.rs (target\debug\deps\CapsLang-e0eb40b994a3a606.exe)
error: test failed, to rerun pass `--bin CapsLang`
exit 101
```

```text
$ cargo test startup_

running 7 tests
test startup::tests::startup_args_delete_names_task ... ok
test startup::tests::startup_args_create_points_at_xml_file ... ok
test startup::tests::startup_task_xml_escapes_exe_path ... ok
test startup::tests::startup_level_number_round_trips ... ok
test startup::tests::startup_task_xml_highest_uses_highest_available_and_priority_1 ... ok
test startup::tests::startup_level_from_number_maps_known_and_unknown ... ok
test startup::tests::startup_task_xml_high_uses_least_privilege_and_priority_2 ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 12 filtered out; finished in 0.00s

   Compiling capslang v0.1.0 (G:\NakornCode\git\capslang\.loom\worktrees\20261206-2150-startup-priority-menu)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.41s
     Running unittests src\main.rs (target\debug\deps\CapsLang-e0eb40b994a3a606.exe)
exit 0
```

