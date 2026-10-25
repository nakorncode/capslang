# Changelog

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
