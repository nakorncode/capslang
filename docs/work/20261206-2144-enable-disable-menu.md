---
status: done
created: 2026-12-06T21:44:44+07:00
---

# Enable or disable CapsLang from the tray menu

## Problem

A user sometimes needs CapsLock to behave normally for a while, for example in a game or a remote session. Today the only way to stop the remap is to exit the program, which also loses the tray icon.

## Decisions

| # | Decision | Why |
|---|---|---|
| D1 | The tray menu gets a checkable entry named Enabled, above Exit; checked means CapsLock changes the input language | Matches the user's ask for an enable and disable switch in the tray menu. Source: the user's words, 2026-12-06 |
| D2 | While disabled the hook stays installed but lets every key through | Re-enabling is instant and needs no reinstall |
| D3 | The choice is saved in the current user's registry under a CapsLang key as a number value, and read at start; the default is enabled | Survives restarts without a settings file or a serialization crate, in line with the minimal-technique decision of the first work item |
| D4 | One small settings module reads and writes number values by name under that key, so later settings reuse it | The next two work items store more values |

Withdrawn: a JSON or text settings file; a separate disable hotkey.

## Done when

- [ ] The menu shows Enabled with a check mark when enabled, and choosing it toggles the check mark.
- [ ] While disabled, CapsLock toggles capital letters as normal (checked by hand).
- [ ] After choosing Disabled and restarting the program, it starts disabled; with no saved value it starts enabled.
- [ ] `cargo test` passes, including a settings round trip: writing a number value and reading it back returns it, and a missing name returns the default.
- [ ] `cargo build --release` succeeds and the executable stays under 300 KB.

## Result

The tray menu now has an Enabled entry above Exit. Unchecking it makes CapsLock behave normally again without closing the program, and the choice is remembered the next time CapsLang starts. Modifier keys and startup options are not done yet.

- person: Menu shows Enabled with a check mark, choosing it toggles the check mark
- person: While disabled, CapsLock toggles capital letters as normal
- person: After choosing Disabled and restarting, it starts disabled; no saved value starts enabled
- ran: `cargo test` passes, including a settings round trip and a missing-name default
- ran: `cargo build --release` succeeds and the exe is under 300 KB

Left for the owner when the work closed:

The rows marked person above need one hand run on Windows. No other command is needed.

Commits: f24ce5f.
