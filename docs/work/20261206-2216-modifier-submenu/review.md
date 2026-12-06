---
work_item: 20261206-2216-modifier-submenu
created: 2026-12-06T22:40:00+07:00
base: 5bbf7994ad63c0ee610756b99ba7f9bbd5496418
verdict: pass
---

# Review: Clearer submenu for Shift, Ctrl and Alt with CapsLock

## Checked

- Depth: light. One task, a menu structure change and README wording; no auth, data handling, migrations or payments.
- Spec: the diff of src/tray.rs and README.md was read against D1 to D4 and the acceptance items. The submenu is a popup attached with MF_POPUP, like the Start with Windows one. DestroyMenu on the parent also destroys the attached submenus, so the handle does not leak. Ids 3, 4 and 5, the WM_COMMAND branch, toggle_modifier, the saved names and the defaults are unchanged.
- Standards: AGENTS.md rules (English documents, loom layout) hold. No smell found.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| Tray menu shows the submenu with three checkable entries, check marks matching saved choices | person | Code read: check flags come from modifier_mask. A person must right-click the tray icon and look. |
| Choosing an entry flips its check and takes effect at once; several can be checked | person | Code read: the toggle path is unchanged. A person must click entries and test CapsLock with the keys. |
| Saved value names and defaults unchanged | read | The diff only changes menu text; the names ShiftCapsLock, CtrlCapsLock and AltCapsLock are untouched. |
| README.md uses the same title and entry names and explains them plainly | read | The README names "Use real Caps Lock with" and the three entries, and explains them. |
| `cargo build --release` and `cargo test` pass, exe under 300 KB | ran | task 01 evidence for the build; this review ran cargo test (19 passed) and the build; CapsLang.exe is 219136 bytes. |

## Findings

| # | Finding | Severity | Resolution |
|---|---|---|---|
| none | No findings | n/a | n/a |

## Accepted debt

none
