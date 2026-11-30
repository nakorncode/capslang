# Changelog

## 1.0.5

### Added
- `hook result=ok|err` diagnostic event, so a hook that fails to install is visible in the log.

### Changed
- Once the elevated CapsLang is running, the keyboard hook is installed before startup registration, so the remap does not wait on registration; the measured gap from process start to the `register` log line was 0.14-3.59 s at logon.
- CI now gates on `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings`.

### Fixed
- Docs only: README no longer claims CapsLang starts before other startup apps; the measured sign-in position is what the script reports. The 1.0.4 entry above made that claim wrongly, and README plus this entry supersede it.

## 1.0.4

### Added
- **High priority startup** tray option. When on, CapsLang starts at the beginning of sign-in from an elevated task (`NakornCode\CapsLang Startup`), before other startup apps and before Explorer. It turns Launch on startup on. Turning it off removes the task and returns to the Run key.
- `scripts/check-startup-order.ps1` shows where CapsLang started among user processes after the last boot, and prints its diagnostic log for that boot.
- Diagnostic log events: `start` records `mode=startup|manual`, `shell` records how long CapsLang waited for the taskbar, and `register` records `high=`.

### Changed
- The keyboard hook is installed before the tray, so CapsLock works while Windows is still starting.
- The uninstaller also removes the `NakornCode\CapsLang Startup` task.
- Glossary: "Process priority" is the name for the process priority setting; "High priority startup" is the sign-in option.

## 1.0.3

- Fix Launch on startup after Fast Startup and silent unelevated handoff.

## 1.0.1 and earlier

See the git history for the earlier releases.
