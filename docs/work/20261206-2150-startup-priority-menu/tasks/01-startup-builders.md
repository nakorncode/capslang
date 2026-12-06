---
id: 01
status: open
blocked_by: []
owns: [Cargo.toml, src/startup.rs, src/main.rs]
verify: cargo test startup_
test_first: true
---

# Startup builders and the Run key

## Goal

A startup module exists with pure builders for the task XML and the task tool arguments, and functions to write and remove the Run key value.

## Acceptance

- [ ] `src/startup.rs` has `pub enum Level { Off, Low, High, Highest }` with `pub fn from_number(n: u32) -> Level` (unknown gives Off) and `pub fn number(self) -> u32` (0 to 3).
- [ ] `pub fn task_xml(level: Level, exe: &str) -> String` returns a Task Scheduler XML document with a LogonTrigger, the quoted executable as the action command, `ExecutionTimeLimit` PT0S, `DisallowStartIfOnBatteries` false, `StopIfGoingOnBatteries` false, `MultipleInstancesPolicy` IgnoreNew; for High: `RunLevel` LeastPrivilege and `Priority` 2; for Highest: `RunLevel` HighestAvailable and `Priority` 1. Tests `startup_task_xml_*` prove those for both levels and that the exe path is XML-escaped.
- [ ] `pub fn create_args(xml_path: &str) -> String` returns `/Create /TN CapsLang /XML "<path>" /F` and `pub fn delete_args() -> String` returns `/Delete /TN CapsLang /F`; tests `startup_args_*` prove both.
- [ ] `pub fn set_run_key(exe: &str)` writes a REG_SZ value `CapsLang` (the exe path in double quotes) under `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run`, and `pub fn clear_run_key()` deletes it, ignoring a missing value; `pub fn has_run_key() -> bool`. A test `startup_run_key_round_trip` is NOT allowed (it would change the real startup entries).
- [ ] `src/main.rs` declares `mod startup;`; unused items are marked with a module-level `#![allow(dead_code)]` in `src/startup.rs` until the next task uses them.

## Notes

Only `windows-sys`; add Registry features as needed. Keep code small and comment-light.

## Evidence

