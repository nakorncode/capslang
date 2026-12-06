---
work_item: 20261206-2231-program-icon
created: 2026-12-06T22:34:17+07:00
---

# Report: CapsLang logo as the program icon

## Result

The chosen CapsLang logo, the speech bubble with a caps arrow, is now the icon of the program file, the tray icon and the installer. The icon file holds seven sizes from 16 to 256 pixels. The logo sources, including the other four designs, are kept in the logos folder. No trademark or image search has been done for the logo yet.

## Try it

1. Build with `cargo build --release` and look at `targeteleaseCapsLang.exe` in Explorer; it shows the logo.
2. Close any running CapsLang, start the new file and look at the tray icon; it shows the logo, sharp at the small size.
3. After the installer is built on GitHub, check that its file and the uninstall entry show the logo.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| assets/capslang.ico exists and holds the sizes of D3 | ran | evidence/task-01.md |
| The built executable shows the logo as its file icon | person | Open target\release\CapsLang.exe in Explorer and confirm the bubble logo |
| The tray icon is the logo, sharp at the small size | person | Run the program and look at the notification area; not started in this review |
| The installer script uses the icon file for the installer and the uninstall entry | read | SetupIconFile added; UninstallDisplayIcon already points at the exe, which carries the icon |
| `cargo build --release` and `cargo test` pass, exe under 300 KB, no new runtime dependency, CI needs no new tool | ran | evidence/task-02.md and this review's full check |

## Unsure choices

None.

## Undo

Revert the two feature commits of this work item, newest first, or delete the branch before it is merged.

## Needs you

The Explorer icon and the tray icon rows marked person above need a look on Windows. Before real use, search for the logo with a reverse image search and a trademark database.

## Lessons

The review could not open the built file to see the icon, so the check is by eye. Add an automatic check of the embedded icon if the icon changes again.
