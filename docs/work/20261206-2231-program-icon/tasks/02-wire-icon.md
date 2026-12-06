---
id: 02
status: done
blocked_by: [01]
owns: [Cargo.toml, Cargo.lock, build.rs, src/tray.rs, installer/CapsLang.iss]
verify: cargo build --release
test_first: false
---

# Use the icon in the executable, tray and installer

## Goal

The executable, the tray and the installer show the logo.

## Acceptance

- [x] build.rs embeds assets/capslang.ico as icon resource 1 with a build-only helper crate; Cargo.toml lists it under build-dependencies only.
- [x] src/tray.rs loads icon resource 1 at the small icon size (system metric) instead of the stock icon.
- [x] installer/CapsLang.iss sets SetupIconFile to the icon file.
- [x] `cargo build --release` passes with no warnings and the exe is under 300 KB.

## Notes

Only the build-only crate is new. If embedding the 256 size fails, regenerate the icon without it (that is an edit to assets/capslang.ico owned by task 01; report instead of editing and the lead will do it).

## Evidence

```text
$ cargo build --release
    Finished `release` profile [optimized] target(s) in 0.02s
exit 0
```

