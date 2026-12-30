# Plan

What may come next. A row here is no promise.

Highest id used: P14

Status: ⬜ todo · ⏳ doing · ✅ done · 🔴 blocked · 💤 later · 🗑️ dropped

## Core

| ID | Status | Item | Work |
|---|---|---|---|
| P1 | ✅ done | A minimal Rust Windows tray app that turns CapsLock into a change-input-language action | 20261206-2139-capslock-language-switch |
| P2 | ✅ done | Tray menu entry to enable or disable the CapsLock remap | 20261206-2144-enable-disable-menu |
| P3 | ✅ done | Tray menu option so Shift, Ctrl or Alt plus CapsLock sends the original CapsLock action | 20261206-2147-modifier-capslock-passthrough |
| P9 | ✅ done | Group the modifier entries into one tray submenu with plain-language names | 20261206-2216-modifier-submenu |
| P4 | ✅ done | Tray menu option to start with Windows at low, high or highest priority | 20261206-2150-startup-priority-menu |
| P10 | ✅ done | Use the CapsLang logo as the tray, executable and installer icon | 20261206-2231-program-icon |
| P11 | ✅ done | Make the program icon transparent instead of white | 20261207-0836-transparent-icon |
| P14 | ⏳ doing | A macOS-style language indicator at the text caret, with an on/off menu entry | 20261230-1716-language-indicator |

## Release

| ID | Status | Item | Work |
|---|---|---|---|
| P5 | ✅ done | README.md with usage details | 20261206-2155-readme |
| P6 | ✅ done | CI that builds a Windows installer | 20261206-2157-windows-installer-ci |
| P8 | ✅ done | Add an MIT license file and name it in README.md and the Cargo manifest | 20261206-2207-mit-license |
| P7 | ✅ done | Prepare the push to nakorncode/capslang as v1.0.0 with a downloadable release page linked from README.md | 20261206-2237-release-1-0-0 |

## Orders

| ID | Status | Item | Work |
|---|---|---|---|
| P12 | ✅ done | Set the package version to 1.0.1 for the transparent icon fix so a new tag v1.0.1 can publish a release whose installer has the transparent icon | 20261207-0842-version-1-0-1 |
| P13 | ✅ done | Patch version 1.0.2 with a tight program icon and a disabled About line with the version in the tray menu | 20261208-0916-minor-1-1-0 |

## Notes

### P1

Rust, with the most minimal techniques possible: the program is tiny and only converts CapsLock into an input language switch. It runs as a Windows background service with a tray icon.

### P4

The startup priority choices are low, high and highest.

### P7

The release page must offer the installer for download, and README.md must link to it.
