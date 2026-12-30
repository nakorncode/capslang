---
status: done
created: 2026-12-06T21:39:15+07:00
---

# CapsLock changes the input language

## Problem

Windows users who type in more than one language want one big, easy key to change the input language. CapsLock is rarely needed on its own and sits in a convenient place, but today it only toggles capital letters.

The program must stay tiny. It is a small tray program for Windows that turns CapsLock into a change-input-language action and does nothing else.

## Decisions

| # | Decision | Why |
|---|---|---|
| D1 | The program is one per-user Rust executable that runs in the background with a notification-area icon, not a Windows service manager service | A low-level keyboard hook only works inside the signed-in user's desktop session, which a service manager service cannot reach |
| D2 | The only dependency is the raw Windows bindings crate, with no tray, image, serialization or runtime crates | The program is tiny and the user asked for the most minimal technique. Source: the user's words, 2026-12-06 |
| D3 | The release profile optimizes for size with link-time optimization, one code generation unit, stripped symbols and abort on panic | Smaller binary, in line with D2 |
| D4 | CapsLock is detected with a low-level keyboard hook that swallows both the key press and the key release, and then asks Windows for the next input language | This is the usual way to remap one key globally without a driver |
| D5 | The next language is requested by posting the forward change-language request to the foreground window; when there is no foreground window or the post fails, the next layout from the installed layout list is activated directly | Some shell windows ignore the request, and the direct path covers them |
| D6 | The tray icon uses the stock application icon for 1.0.0 | A custom icon is outside the order and costs a build step |
| D7 | Only one copy runs at a time, using a named mutex; a second start exits quietly | Two hooks would switch the language twice per press |
| D8 | The tray menu in this work item has only an Exit entry; later work items add the settings | Keeps this item small. Source: the user's words, 2026-12-06 |

Withdrawn: a real Windows service, a tray crate, a JSON settings file.

## Done when

- [x] `cargo build --release` succeeds and the executable is under 300 KB.
- [x] The only entry under dependencies is the raw Windows bindings crate.
- [x] `cargo test` passes, including the cases of the layout cycling function: wrap at the end, unknown current layout, one layout and none.
- [ ] Pressing CapsLock changes the input language of the focused window and does not toggle capital letters (checked by hand on a machine with two layouts).
- [ ] A tray icon is shown, its right-click menu has Exit, and Exit closes the program and removes the icon.
- [ ] Starting a second copy exits at once and leaves one tray icon.

## Result

CapsLang now exists as a small Rust program for Windows. While it runs, the CapsLock key changes the input language instead of toggling capital letters, and a tray icon with an Exit menu shows that it is running. Only one copy runs at a time. The enable and disable switch, the modifier keys and the startup options are not done yet.

- ran: `cargo build --release` succeeds, executable under 300 KB
- ran: Only dependency is the raw Windows bindings crate
- ran: `cargo test` passes, including wrap, unknown current, one layout, none
- person: CapsLock changes the input language and does not toggle capitals
- person: Tray icon shown, right-click menu has Exit, Exit closes and removes the icon
- person: A second copy exits at once and leaves one icon

Left for the owner when the work closed:

The three rows marked person above need one hand run on a Windows desktop with two input languages. No other command is needed.

Commits: 115b946, 2537e65.
