---
status: done
created: 2026-12-07T08:36:05+07:00
---

# Transparent program icon

## Problem

The program icon shows a white square around the logo. The logo has no background shape, but the pictures put into the icon file were rendered on an opaque white background, so the icon is not transparent in the tray, in Explorer or in the installer.

## Decisions

| # | Decision | Why |
|---|---|---|
| D1 | The icon file is built again from pictures rendered with a transparent background, at the same seven sizes | The cause is the white fill of the preview renderer, not the logo file. Source: the user's report, 2026-12-07 |
| D2 | Transparent pictures of the chosen logo are kept in an exports folder next to the logo sources, apart from the white previews | The updated logo tool separates previews from deliverables |
| D3 | The logo source file and the code that loads the icon do not change | The source was already transparent, and the build embeds whatever the icon file holds |

Withdrawn: adding a background tile to the logo; changing the build script.

## Done when

- [x] assets/capslang.ico holds the same seven sizes, and the corner pixel of its 256 and 32 pixel images has alpha 0 while the logo's own pixels are opaque.
- [x] logos/capslang/exports holds transparent pictures of the chosen logo.
- [ ] `cargo build --release` passes and the executable shows the transparent icon (checked by hand in Explorer and the tray).

## Result

The program icon is now transparent. The logo file was already transparent, but the pictures put into the icon file had been drawn on a white background by the preview tool. They are redrawn without a background at the same seven sizes, and the transparent pictures are kept in the logo exports folder. The logo tool now has a transparent option so this does not happen again.

- ran: assets/capslang.ico holds the same seven sizes, and the corner pixel of its 256 and 32 pixel images has alpha 0 while the logo's own pixels are opaque
- ran: logos/capslang/exports holds transparent pictures of the chosen logo
- person: `cargo build --release` passes and the executable shows the transparent icon (checked by hand in Explorer and the tray)

Left for the owner when the work closed:

The Explorer and tray icon row marked person above needs a look on Windows. The icon in a release already published is still the white one; a new tag is needed to publish the fix.

Commits: 6025829.
