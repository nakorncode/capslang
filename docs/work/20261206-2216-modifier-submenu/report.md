---
work_item: 20261206-2216-modifier-submenu
created: 2026-12-06T22:17:33+07:00
---

# Report: Clearer submenu for Shift, Ctrl and Alt with CapsLock

## Result

The three tray entries about Shift, Ctrl and Alt with CapsLock are now one submenu named "Use real Caps Lock with". Its entries read "Shift + CapsLock", "Ctrl + CapsLock" and "Alt + CapsLock", and any number can be checked. Your earlier choices and the defaults are unchanged. The README uses the same words.

## Try it

1. Build and start the program (close any running copy first).
2. Right-click the tray icon and open "Use real Caps Lock with".
3. Check or uncheck entries and see the marks change at once.
4. Hold a checked key and press CapsLock; capital letters toggle. With the key unchecked, the language changes.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| Tray menu shows the submenu with three checkable entries, check marks matching saved choices | person | Code read: check flags come from modifier_mask. A person must right-click the tray icon and look. |
| Choosing an entry flips its check and takes effect at once; several can be checked | person | Code read: the toggle path is unchanged. A person must click entries and test CapsLock with the keys. |
| Saved value names and defaults unchanged | read | The diff only changes menu text; the names ShiftCapsLock, CtrlCapsLock and AltCapsLock are untouched. |
| README.md uses the same title and entry names and explains them plainly | read | The README names "Use real Caps Lock with" and the three entries, and explains them. |
| `cargo build --release` and `cargo test` pass, exe under 300 KB | ran | evidence/task-01.md evidence for the build; this review ran cargo test (19 passed) and the build; CapsLang.exe is 219136 bytes. |

## Unsure choices

None.

## Undo

Revert the single feature commit of this work item, or delete the branch before it is merged.

## Needs you

The two menu rows marked person above need a hand run on Windows.

## Lessons

None.
