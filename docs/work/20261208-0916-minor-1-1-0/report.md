---
work_item: 20261208-0916-minor-1-1-0
created: 2026-12-08T09:16:00+07:00
---

# Report: Version 1.0.2 with a tighter icon and an About line in the tray

## Result

The package version is now 1.0.2. The program icon is cropped so the logo fills its frame, and it is rebuilt at the same seven sizes. The tray menu starts with a grey, unclickable line "About CapsLang 1.0.2" and a separator above the existing entries. Nothing was pushed or tagged.

## Try it

1. Run `cargo build --release` and open `target\release\CapsLang.exe`.
2. Right-click the tray icon. The first line reads "About CapsLang 1.0.2", is grey, and clicking it does nothing.
3. Check that the icon in the tray and in Explorer fills its square more than before.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| Cargo.toml and Cargo.lock show 1.0.2; tests pass | ran | `cargo test --release`: 19 passed, 0 failed |
| The icon SVG has a square viewBox with at most 1/32 free | ran | viewBox 3.5 4.5 57 57; art spans x 4 to 60 and y 6 to 60 |
| The icon file has seven sizes; corners at alpha 0; art fills 90% | ran | Pillow: sizes 16 to 256; corner alpha 0 at 256 and 32; art spans 252 of 256 px wide |
| The tray menu shows the disabled About line first | ran (compiled) | `cargo build --release` exit 0; the menu was not opened on screen |

## Unsure choices

None.

## Undo

Revert the commits of this work item on `main`, or reset to the commit before the merge. The tag and release do not exist yet.

## Needs you

Run these commands when you are ready to publish. Check the tray menu by hand first.

```
git push origin main
git tag -a v1.0.2 -m "CapsLang 1.0.2"
git push origin v1.0.2
```

## Lessons

The spec's render command listed a 20 px size, but the icon needs only 16 to 256 px. The spec was not updated, and the task notes record the sizes that were used.
