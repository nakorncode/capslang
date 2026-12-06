---
id: 01
status: done
blocked_by: []
owns: [src/tray.rs, README.md]
verify: cargo build --release
test_first: false
---

# Modifier submenu and README wording

## Goal

The three modifier entries live in one submenu with plain wording, and the README matches.

## Acceptance

- [x] src/tray.rs builds a popup submenu titled "Use real Caps Lock with" holding the entries "Shift + CapsLock", "Ctrl + CapsLock" and "Alt + CapsLock", keeping ids 3, 4 and 5 and the same flip, save and apply code, in the position of the old three entries.
- [x] README.md: the table rows for the three old entries are replaced by one row for the submenu, a sentence explains that a checked key makes that key plus CapsLock give the normal Caps Lock, and the text under "Using it" uses the same names.
- [x] `cargo build --release` passes with no warnings and the exe is under 300 KB.

## Notes

Follow the Start with Windows submenu code for the popup. Only src/tray.rs and README.md change. Do not touch the saved value names or defaults.

## Evidence

```text
$ cargo build --release
    Finished `release` profile [optimized] target(s) in 0.01s
exit 0
```

