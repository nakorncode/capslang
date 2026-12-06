---
id: 20261206-2144-enable-disable-menu
status: active
created: 2026-12-06T21:44:44+07:00
kind: feature
---

# Enable or disable CapsLang from the tray menu

## Problem

A user sometimes needs CapsLock to behave normally for a while, for example in a game or a remote session. Today the only way to stop the remap is to exit the program, which also loses the tray icon.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | The tray menu gets a checkable entry named Enabled, above Exit; checked means CapsLock changes the input language | Matches the user's ask for an enable and disable switch in the tray menu | the user's words, 2026-12-06 |
| D2 | While disabled the hook stays installed but lets every key through | Re-enabling is instant and needs no reinstall | assistant |
| D3 | The choice is saved in the current user's registry under a CapsLang key as a number value, and read at start; the default is enabled | Survives restarts without a settings file or a serialization crate, in line with the minimal-technique decision of the first work item | assistant |
| D4 | One small settings module reads and writes number values by name under that key, so later settings reuse it | The next two work items store more values | assistant |

Withdrawn: a JSON or text settings file; a separate disable hotkey.

## Acceptance

- [ ] The menu shows Enabled with a check mark when enabled, and choosing it toggles the check mark.
- [ ] While disabled, CapsLock toggles capital letters as normal (checked by hand).
- [ ] After choosing Disabled and restarting the program, it starts disabled; with no saved value it starts enabled.
- [ ] `cargo test` passes, including a settings round trip: writing a number value and reading it back returns it, and a missing name returns the default.
- [ ] `cargo build --release` succeeds and the executable stays under 300 KB.

## Out of scope

- Modifier keys and startup settings, which are later work items.

## Technical shape

A settings module wraps the registry calls. The keyboard module holds an enabled flag that the hook reads on every CapsLock event, and a function to set it. The tray module builds the menu with the check state and applies and saves a toggle. The main module reads the saved value before the hook is installed.

## Risks and unverified facts

- The by-hand behaviour of a disabled CapsLock cannot be proven by an automated test; the owner confirms it.

## Provenance

- Roadmap row R2 and the user's direction of 2026-12-06.
