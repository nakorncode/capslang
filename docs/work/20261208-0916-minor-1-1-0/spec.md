---
id: 20261208-0916-minor-1-1-0
status: done
created: 2026-12-08T09:16:00+07:00
kind: feature
---

# Version 1.0.2: tighter program icon and About line in the tray menu

## Problem

The program icon looks small next to other tray and taskbar icons because the logo artboard leaves a wide empty margin around the mark. The tray menu also has no way to show which version of the program is running, so the owner has to guess or open another window.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | The next release is a patch version, 1.0.2 | The icon fix is a fix; the About line is a small addition the user accepted as part of a patch | the user's words, 2026-12-08 |
| D2 | The icon is cropped from the chosen logo (variant-05-bubble-flat) into a separate icon source whose square viewBox fits the art with at most 1/32 of the side free on the longer axis; the logo source keeps its margin | The logo file is a deliverable with its own artboard; only the icon needs to fill the frame | the user's words, 2026-12-08; logo-design skill step 8 |
| D3 | The icon file keeps the same seven sizes as before (16, 24, 32, 48, 64, 128, 256) and is rebuilt from pictures rendered with a transparent background | The build embeds the icon file as is; the sizes are unchanged so Explorer and the tray pick the same ones | assistant |
| D4 | The tray menu gets a disabled, read-only first line "About CapsLang <version>" above a separator; it opens no dialog | The user asked for About and the version without a click | the user's words, 2026-12-08 |
| D5 | The version text comes from the package version at build time | Keeps the menu line equal to Cargo.toml without a second place to edit | assistant |

Withdrawn: a separate About dialog (the user asked not to open one); a smaller font for the menu line (a Windows menu item cannot change its font size, so the line uses the normal menu font).

## Acceptance

- [ ] Cargo.toml and Cargo.lock show version 1.0.2, and `cargo test --release` passes.
- [ ] logos/capslang/capslang-icon.svg has a square viewBox that fits the art with at most 1/32 of the side free on the longer axis, and `node scripts/render_png.mjs logos/capslang/capslang-icon.svg <dir> 256 64 48 32 24 20 16 --icon` exits 0.
- [ ] assets/capslang.ico holds the seven sizes, the corner pixel of its 256 and 32 pixel images has alpha 0, and the art fills at least 90% of each image in both directions.
- [ ] The tray right-click menu shows a disabled first line "About CapsLang 1.0.2", then a separator, then the existing entries; the line cannot be clicked.

## Out of scope

- Pushing, tagging, or publishing the 1.0.2 release (the owner does this by hand, as before).
- The installer script and the release workflow.
- Changing the logo variants other than the icon crop.

## Technical shape

A new SVG file holds the chosen logo with a tight viewBox. The icon file is rebuilt from its transparent renders. The tray module adds one disabled menu item and one separator before the Exit entry, using the version from the package environment at build time.

## Risks and unverified facts

- The icon build uses Pillow to assemble the ICO file, which is assumed to keep the sizes and alpha; the check in the acceptance list proves it.
- The tray's look on Windows is checked by hand: undecided: none in code, but the owner should confirm the menu line in the real tray.

## Provenance

- The user's request of 2026-12-08 (this conversation).
- The logo-design skill, step 8 (icon crop), and the closed work item 20261207-0836-transparent-icon.
