---
status: active
created: 2026-12-30T17:16:00+07:00
---

# A macOS-style language indicator appears at the text caret after CapsLock

## Problem

After pressing CapsLock the user cannot tell which input language they are now typing in without looking at the
taskbar. macOS shows a small pill at the text caret. It must not get in the way of full-screen or borderless
apps and games, and it must be possible to turn it off. Research:
`docs/research/20261230-1703-caret-language-indicator.md`.

## Decisions

| # | Decision | Why |
|---|---|---|
| D1 | The pill lists every installed language as its two-letter code, highlights the current one, sits centred below the caret (above when there is no room), slides the highlight from the previous language and fades out after about 1.2 s | The owner asked for it to look like macOS and sent a picture of its pill |
| D2 | It follows the Windows light or dark app theme | Same as macOS |
| D3 | Nothing is shown without a caret, while the foreground window covers its monitor, while Windows reports a full-screen or presentation state, or while the mouse pointer is confined | The owner asked that games and full-screen apps are not disturbed |
| D4 | It runs on its own thread; the keyboard hook only posts a message to it | A cross-process caret query must not run inside a low-level hook |
| D5 | Drawn by the program itself with `windows-sys` only: shapes computed per pixel, text through GDI, shown with a layered click-through window | Smooth edges without a new dependency |
| D6 | The tray menu gets "Show language indicator", saved as `Indicator`, on by default | The owner asked for enable and disable |
| D7 | A left click also shows the pill with the current language, without a slide; the tray entry "Show on click" turns that off, on by default | The owner asked to see the current language whenever they click into an app |
| D8 | Releasing Alt+Shift with no other key shows the pill, as CapsLock does; replaces the CapsLock-only choice | The owner switches with Alt+Shift too and asked for the same behaviour |
| D9 | A CapsLock switch is requested from the focused window, not the foreground window | The owner found that the language did not change in a Windows text box |

## Done when

- [x] `cargo test --release` passes and the release executable stays under 300 KB.
- [x] A rendered picture of the pill in both themes looks like the macOS pill (looked at).
- [ ] In a text field, CapsLock shows the pill at the caret with the new language highlighted (by hand).
- [ ] In a full-screen or borderless window nothing appears (by hand).
- [ ] Unchecking the menu entry stops it, and the choice survives a restart (by hand).

## Tasks

- [x] T1 Find the caret, the languages and the reasons to stay hidden. Files: `src/target.rs`, `src/main.rs` (module line), `Cargo.toml`. Check: `cargo test --release`.
- [x] T2 Draw the pill and show it in a layered window. Files: `src/render.rs`, `src/overlay.rs`, `src/main.rs` (module lines), `Cargo.toml`. Check: `cargo test --release`, and look at the rendered pictures.
- [x] T3 Indicator thread, CapsLock hook call, tray entry and README. Files: `src/indicator.rs`, `src/keyboard.rs`, `src/tray.rs`, `src/main.rs`, `README.md`. Check: `cargo test --release`.
- [ ] T4 Request the switch from the focused window; show the pill after Alt+Shift and after a click; tray entry "Show on click". Files: `src/keyboard.rs`, `src/indicator.rs`, `src/tray.rs`, `src/main.rs`, `README.md`. Check: `cargo test --release`.
- [ ] T5 Fix the pill in the Start menu search, terminals, elevated windows and LINE, from what a caret probe reports there. Files: `src/target.rs`, `src/overlay.rs`, `src/indicator.rs`. Check: `cargo test --release`, and by hand.
