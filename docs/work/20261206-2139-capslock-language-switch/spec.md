---
id: 20261206-2139-capslock-language-switch
status: active
created: 2026-12-06T21:39:15+07:00
kind: feature
---

# CapsLock changes the input language

## Problem

Windows users who type in more than one language want one big, easy key to change the input language. CapsLock is rarely needed on its own and sits in a convenient place, but today it only toggles capital letters.

The program must stay tiny. It is a small tray program for Windows that turns CapsLock into a change-input-language action and does nothing else.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | The program is one per-user Rust executable that runs in the background with a notification-area icon, not a Windows service manager service | A low-level keyboard hook only works inside the signed-in user's desktop session, which a service manager service cannot reach | assistant |
| D2 | The only dependency is the raw Windows bindings crate, with no tray, image, serialization or runtime crates | The program is tiny and the user asked for the most minimal technique | the user's words, 2026-12-06 |
| D3 | The release profile optimizes for size with link-time optimization, one code generation unit, stripped symbols and abort on panic | Smaller binary, in line with D2 | assistant |
| D4 | CapsLock is detected with a low-level keyboard hook that swallows both the key press and the key release, and then asks Windows for the next input language | This is the usual way to remap one key globally without a driver | assistant |
| D5 | The next language is requested by posting the forward change-language request to the foreground window; when there is no foreground window or the post fails, the next layout from the installed layout list is activated directly | Some shell windows ignore the request, and the direct path covers them | assistant |
| D6 | The tray icon uses the stock application icon for 1.0.0 | A custom icon is outside the order and costs a build step | assistant |
| D7 | Only one copy runs at a time, using a named mutex; a second start exits quietly | Two hooks would switch the language twice per press | assistant |
| D8 | The tray menu in this work item has only an Exit entry; later work items add the settings | Keeps this item small | the user's words, 2026-12-06 |

Withdrawn: a real Windows service, a tray crate, a JSON settings file.

## Acceptance

- [ ] `cargo build --release` succeeds and the executable is under 300 KB.
- [ ] The only entry under dependencies is the raw Windows bindings crate.
- [ ] `cargo test` passes, including the cases of the layout cycling function: wrap at the end, unknown current layout, one layout and none.
- [ ] Pressing CapsLock changes the input language of the focused window and does not toggle capital letters (checked by hand on a machine with two layouts).
- [ ] A tray icon is shown, its right-click menu has Exit, and Exit closes the program and removes the icon.
- [ ] Starting a second copy exits at once and leaves one tray icon.

## Out of scope

- Enable or disable, modifier combinations and startup settings, which are later work items.
- A custom icon, a settings file, logging.

## Technical shape

A keyboard module holds the hook and a pure function that picks the next layout index from a count and the current position. A tray module owns a hidden window, the notification-area icon and its menu. The main module guards against a second copy, installs the hook and runs the tray message loop. The hook runs on the same thread as the tray loop.

## Risks and unverified facts

- Real behaviour with several layouts and in elevated windows cannot be checked by an automated test; the owner confirms it by hand. Elevated windows ignore a non-elevated hook, which the startup work item addresses.

## Provenance

- The order text of the roadmap rows R1 and R2, and the user's direction of 2026-12-06.
