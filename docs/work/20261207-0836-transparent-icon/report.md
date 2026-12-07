---
work_item: 20261207-0836-transparent-icon
created: 2026-12-07T08:37:15+07:00
---

# Report: Transparent program icon

## Result

The program icon is now transparent. The logo file was already transparent, but the pictures put into the icon file had been drawn on a white background by the preview tool. They are redrawn without a background at the same seven sizes, and the transparent pictures are kept in the logo exports folder. The logo tool now has a transparent option so this does not happen again.

## Try it

1. Build with `cargo build --release` and look at `targeteleaseCapsLang.exe` in Explorer; no white square shows around the logo.
2. Start it and look at the tray icon on a light and a dark taskbar.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| assets/capslang.ico holds the same seven sizes, and the corner pixel of its 256 and 32 pixel images has alpha 0 while the logo's own pixels are opaque | ran | evidence/icon-alpha.txt: 7 entries (16, 24, 32, 48, 64, 128, 256), offsets and sizes contiguous and ending at the file length, PNG payloads valid with color type 6, top-left alpha 0 and centre alpha 255 at every size |
| logos/capslang/exports holds transparent pictures of the chosen logo | ran | evidence/icon-alpha.txt: seven PNGs at the same sizes, color type 6, corner alpha 0, centre alpha 255 |
| `cargo build --release` passes and the executable shows the transparent icon (checked by hand in Explorer and the tray) | person | `cargo build --release` passed in this review; a person must look at the icon in Explorer and in the tray. No CapsLang program was started. |

## Unsure choices

None.

## Undo

Revert the single commit of this work item, or delete the branch before it is merged.

## Needs you

The Explorer and tray icon row marked person above needs a look on Windows. The icon in a release already published is still the white one; a new tag is needed to publish the fix.

## Lessons

The preview renderer filled a white background and the icon was built from it without a check. The logo tool now documents the transparent option and a corner-pixel check.
