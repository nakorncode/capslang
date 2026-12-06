---
id: 02
status: done
blocked_by: [01]
owns: [Cargo.toml, src/main.rs, src/tray.rs]
verify: cargo build --release
test_first: false
---

# Tray icon, Exit menu and single instance

## Goal

The program shows a notification-area icon with an Exit menu, replaces the bare message loop with the tray loop, and refuses a second copy.

## Acceptance

- [x] `src/tray.rs` has `pub fn run() -> i32`: it creates a hidden message window, adds a notification-area icon with the stock application icon and the tooltip "CapsLang", shows a popup menu with one entry, Exit, on right click, and runs the message loop; Exit removes the icon and posts quit.
- [x] `src/main.rs` creates a named mutex first and returns at once when it already exists, then calls `keyboard::install()` and `tray::run()`.
- [x] The tray icon is re-added when the taskbar is recreated (the TaskbarCreated broadcast message).
- [x] `cargo build --release` produces `target/release/CapsLang.exe` under 300 KB.

## Notes

Use only `windows-sys`. Keep the hook installation on the same thread as the tray loop. No new dependency, no settings, no other menu entries.

## Evidence

```text
$ cargo build --release
    Finished `release` profile [optimized] target(s) in 0.01s
exit 0
```

