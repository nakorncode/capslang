---
id: 03
status: done
blocked_by: []
owns: [src/tray.rs]
---

# Add a disabled About line with the version to the tray menu

## Goal

The tray right-click menu starts with a disabled, read-only line "About CapsLang <version>", then a separator, then the existing entries. The line opens no dialog.

## Acceptance

- [x] show_menu in src/tray.rs appends the line first with MF_STRING | MF_GRAYED (or MF_DISABLED), text built from env!("CARGO_PKG_VERSION"), followed by MF_SEPARATOR.
- [x] The Exit entry and the other entries keep their ids and order.
- [x] `cargo build --release` and `cargo test --release` pass; output is written to a file and its totals are read from it.

## Notes

Use a fixed id for the line only if it is needed; a disabled item does not send WM_COMMAND, so no new id is required. Build the wide string with the existing `wide` helper. Add the needed constants to the windows-sys import list.

- Ran `cargo build --release` (output in the session scratchpad, build-03.txt): Finished, exit 0, no warnings.
- Ran `cargo test --release` (output in the session scratchpad, test-03.txt): 19 passed, 0 failed, exit 0. Menu rendering itself was not exercised, only compiled.
