---
id: 01
status: open
blocked_by: []
owns: [Cargo.toml, src/settings.rs, src/keyboard.rs, src/tray.rs, src/main.rs]
verify: cargo test settings
test_first: true
---

# Enabled toggle in the tray menu with a saved value

## Goal

The tray menu has a checkable Enabled entry that switches the remap on and off and remembers the choice across restarts.

## Acceptance

- [ ] `src/settings.rs` has `pub fn get(name: &str, default: u32) -> u32` and `pub fn set(name: &str, value: u32)` reading and writing a DWORD under `HKEY_CURRENT_USER\Software\CapsLang`; a missing key or value returns the default. Tests named `settings_*` prove a round trip (use a value name starting `Test`) and that a missing name returns the default.
- [ ] `src/keyboard.rs` has `pub fn set_enabled(on: bool)` backed by an atomic flag that defaults to true; the hook passes every key through to the next hook while the flag is false.
- [ ] `src/tray.rs` shows a menu entry "Enabled" above Exit, checked when enabled; choosing it flips the flag, saves value name `Enabled` (1 or 0) with `settings::set`, and takes effect at once.
- [ ] `src/main.rs` reads `settings::get("Enabled", 1)` and calls `keyboard::set_enabled` before installing the hook.
- [ ] `cargo build --release` passes and the exe is under 300 KB.

## Notes

Only `windows-sys`; add the Registry feature to Cargo.toml. Keep the tray menu state in the tray module (read the flag from the keyboard module when building the menu). Keep code small and comment-light.

## Evidence

