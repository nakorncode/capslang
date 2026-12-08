---
id: 02
status: open
blocked_by: []
owns: [logos/capslang/capslang-icon.svg, logos/capslang/exports, assets/capslang.ico]
---

# Crop the icon and rebuild assets/capslang.ico

## Goal

The icon source has a tight square viewBox around the chosen logo, and assets/capslang.ico is rebuilt from transparent renders of it at the seven sizes.

## Acceptance

- [ ] logos/capslang/capslang-icon.svg is the variant-05-bubble-flat art with viewBox "3.5 4.5 57 57" (art spans x 4 to 60 and y 6 to 60).
- [ ] `node "$HOME/.claude/skills/logo-design/scripts/render_png.mjs" logos/capslang/capslang-icon.svg logos/capslang/exports 256 64 48 32 24 16 --icon` exits 0 (the 20 px size is not in the icon).
- [ ] assets/capslang.ico holds 16, 24, 32, 48, 64, 128 and 256 pixel images, built with Pillow from the PNGs in exports.
- [ ] The corner pixel of the 256 and 32 pixel images has alpha 0.

## Notes

Use the existing exports folder names (for example icon-256.png). Remove the old variant-05-bubble-flat-*.png exports only if they are replaced by the new ones. Run the render command once in the foreground and record the output in the task notes.
