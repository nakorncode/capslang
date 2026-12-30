---
status: done
created: 2026-12-06T22:16:08+07:00
---

# Clearer submenu for Shift, Ctrl and Alt with CapsLock

## Problem

The three tray entries that say "Shift + CapsLock keeps CapsLock" are hard to understand: the words "keeps CapsLock" do not tell a normal user what happens, and three long entries crowd the menu. The user asked for plain wording in a submenu, with several keys still checkable at once.

## Decisions

| # | Decision | Why |
|---|---|---|
| D1 | The three entries move into one submenu titled "Use real Caps Lock with", placed where the three entries were | The title says what a checked key does: holding it gives the normal Caps Lock instead of the language change. Source: the user's request, 2026-12-06 (submenu, plain wording), assistant (the words) |
| D2 | The submenu entries are "Shift + CapsLock", "Ctrl + CapsLock" and "Alt + CapsLock", each checkable, any number checked | Short, and each one reads as the key combination the user presses |
| D3 | Menu ids, saved value names, defaults and the hook behaviour stay as they are; only the menu structure and the words change | Existing saved choices keep working and no logic changes |
| D4 | README.md describes the submenu with the same words as the menu | One wording everywhere |

Withdrawn: radio buttons; renaming the saved values.

## Done when

- [ ] The tray menu shows a submenu "Use real Caps Lock with" holding three checkable entries "Shift + CapsLock", "Ctrl + CapsLock" and "Alt + CapsLock", with check marks matching the saved choices (checked by hand).
- [ ] Choosing an entry flips its check mark and takes effect at once, and several can be checked together (checked by hand).
- [ ] The saved value names and the defaults are unchanged, so an earlier choice still shows after the update (checked by hand).
- [ ] README.md uses the same submenu title and entry names and explains them in plain words.
- [ ] `cargo build --release` and `cargo test` pass and the executable stays under 300 KB.

## Result

The three tray entries about Shift, Ctrl and Alt with CapsLock are now one submenu named "Use real Caps Lock with". Its entries read "Shift + CapsLock", "Ctrl + CapsLock" and "Alt + CapsLock", and any number can be checked. Your earlier choices and the defaults are unchanged. The README uses the same words.

- person: Tray menu shows the submenu with three checkable entries, check marks matching saved choices
- person: Choosing an entry flips its check and takes effect at once; several can be checked
- read: Saved value names and defaults unchanged
- read: README.md uses the same title and entry names and explains them plainly
- ran: `cargo build --release` and `cargo test` pass, exe under 300 KB

Left for the owner when the work closed:

The two menu rows marked person above need a hand run on Windows.

Commits: b5e95be.
