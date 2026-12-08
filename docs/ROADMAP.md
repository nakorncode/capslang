# Roadmap

Optional notes on what may come next. Status follows each row's Work and is written by hand.

Highest id used: R13

## Core

| ID | Item | Work | Status |
|---|---|---|---|
| R1 | A minimal Rust Windows tray app that turns CapsLock into a change-input-language action | 20261206-2139-capslock-language-switch | done |
| R2 | Tray menu entry to enable or disable the CapsLock remap | 20261206-2144-enable-disable-menu | done |
| R3 | Tray menu option so Shift, Ctrl or Alt plus CapsLock sends the original CapsLock action | 20261206-2147-modifier-capslock-passthrough | done |
| R9 | Group the modifier entries into one tray submenu with plain-language names | 20261206-2216-modifier-submenu | done |
| R4 | Tray menu option to start with Windows at low, high or highest priority | 20261206-2150-startup-priority-menu | done |
| R10 | Use the CapsLang logo as the tray, executable and installer icon | 20261206-2231-program-icon | done |
| R11 | Make the program icon transparent instead of white | 20261207-0836-transparent-icon | done |

## Release

| ID | Item | Work | Status |
|---|---|---|---|
| R5 | README.md with usage details | 20261206-2155-readme | done |
| R6 | CI that builds a Windows installer | 20261206-2157-windows-installer-ci | done |
| R8 | Add an MIT license file and name it in README.md and the Cargo manifest | 20261206-2207-mit-license | done |
| R7 | Prepare the push to nakorncode/capslang as v1.0.0 with a downloadable release page linked from README.md | 20261206-2237-release-1-0-0 | done |

## Orders

| ID | Item | Work | Status |
|---|---|---|---|
| R12 | Set the package version to 1.0.1 for the transparent icon fix so a new tag v1.0.1 can publish a release whose installer has the transparent icon | 20261207-0842-version-1-0-1 | done |
| R13 | Patch version 1.0.2 with a tight program icon and a disabled About line with the version in the tray menu | 20261208-0916-minor-1-1-0 | done |

## Notes

### R1

Rust, with the most minimal techniques possible: the program is tiny and only converts CapsLock into an input language switch. It runs as a Windows background service with a tray icon.

### R4

The startup priority choices are low, high and highest.

### R7

The release page must offer the installer for download, and README.md must link to it.
