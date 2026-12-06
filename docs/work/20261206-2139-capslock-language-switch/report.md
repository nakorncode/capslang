---
work_item: 20261206-2139-capslock-language-switch
created: 2026-12-06T21:44:06+07:00
---

# Report: CapsLock changes the input language

## Result

CapsLang now exists as a small Rust program for Windows. While it runs, the CapsLock key changes the input language instead of toggling capital letters, and a tray icon with an Exit menu shows that it is running. Only one copy runs at a time. The enable and disable switch, the modifier keys and the startup options are not done yet.

## Try it

1. Close any other CapsLang that is running.
2. Run `cargo build --release` in the repository folder.
3. Start `targeteleaseCapsLang.exe` and look for the icon in the notification area.
4. Press CapsLock in any window and see the input language change.
5. Right-click the icon and choose Exit; the icon disappears.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| `cargo build --release` succeeds, executable under 300 KB | ran | Release build finished; CapsLang.exe is 108544 bytes (about 106 KB). evidence/task-02.md; size in evidence/dependencies-and-size.txt. |
| Only dependency is the raw Windows bindings crate | ran | evidence/dependencies-and-size.txt (windows-sys 0.101.0 only). |
| `cargo test` passes, including wrap, unknown current, one layout, none | ran | `cargo test` in this review: 4 passed, 0 failed. evidence/task-01.md (red then green). |
| CapsLock changes the input language and does not toggle capitals | person | Needs a machine with two layouts. Read: hook swallows key down and up of VK_CAPITAL, posts the forward change request, falls back to the layout list. |
| Tray icon shown, right-click menu has Exit, Exit closes and removes the icon | person | Needs a desktop session. Read: the menu has one Exit entry; Exit deletes the icon and posts quit. |
| A second copy exits at once and leaves one icon | person | Needs two launches by hand. Read: a named mutex is created and the process returns on ERROR_ALREADY_EXISTS, before the hook and the tray. |

## Unsure choices

None.

## Undo

Revert the two feature commits of this work item, newest first, or delete the branch before it is merged.

## Needs you

The three rows marked person above need one hand run on a Windows desktop with two input languages. No other command is needed.

## Lessons

The review could not test the keyboard hook, so a hand run is still needed. Start the interactive checks as soon as the first build exists.
