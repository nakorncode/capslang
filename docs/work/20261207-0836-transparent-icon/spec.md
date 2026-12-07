---
id: 20261207-0836-transparent-icon
status: active
created: 2026-12-07T08:36:05+07:00
kind: fix
---

# Transparent program icon

## Problem

The program icon shows a white square around the logo. The logo has no background shape, but the pictures put into the icon file were rendered on an opaque white background, so the icon is not transparent in the tray, in Explorer or in the installer.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | The icon file is built again from pictures rendered with a transparent background, at the same seven sizes | The cause is the white fill of the preview renderer, not the logo file | the user's report, 2026-12-07 |
| D2 | Transparent pictures of the chosen logo are kept in an exports folder next to the logo sources, apart from the white previews | The updated logo tool separates previews from deliverables | assistant |
| D3 | The logo source file and the code that loads the icon do not change | The source was already transparent, and the build embeds whatever the icon file holds | assistant |

Withdrawn: adding a background tile to the logo; changing the build script.

## Acceptance

- [ ] assets/capslang.ico holds the same seven sizes, and the corner pixel of its 256 and 32 pixel images has alpha 0 while the logo's own pixels are opaque.
- [ ] logos/capslang/exports holds transparent pictures of the chosen logo.
- [ ] `cargo build --release` passes and the executable shows the transparent icon (checked by hand in Explorer and the tray).

## Out of scope

- The logo design, the installer script and the release.

## Technical shape

Render the chosen logo with the transparent option of the logo tool, assemble the icon file from the pictures, and replace the old file.

## Risks and unverified facts

- The icon the installer embeds is the same file, so the installer needs no change; the first installer build proves it.

## Provenance

- Roadmap row R11 and the user's report of 2026-12-07.
