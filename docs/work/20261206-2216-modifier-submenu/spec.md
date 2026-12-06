---
id: 20261206-2216-modifier-submenu
status: active
created: 2026-12-06T22:16:08+07:00
kind: chore
---

# Clearer submenu for Shift, Ctrl and Alt with CapsLock

## Problem

The three tray entries that say "Shift + CapsLock keeps CapsLock" are hard to understand: the words "keeps CapsLock" do not tell a normal user what happens, and three long entries crowd the menu. The user asked for plain wording in a submenu, with several keys still checkable at once.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | The three entries move into one submenu titled "Use real Caps Lock with", placed where the three entries were | The title says what a checked key does: holding it gives the normal Caps Lock instead of the language change | the user's request, 2026-12-06 (submenu, plain wording), assistant (the words) |
| D2 | The submenu entries are "Shift + CapsLock", "Ctrl + CapsLock" and "Alt + CapsLock", each checkable, any number checked | Short, and each one reads as the key combination the user presses | assistant |
| D3 | Menu ids, saved value names, defaults and the hook behaviour stay as they are; only the menu structure and the words change | Existing saved choices keep working and no logic changes | assistant |
| D4 | README.md describes the submenu with the same words as the menu | One wording everywhere | assistant |

Withdrawn: radio buttons; renaming the saved values.

## Acceptance

- [ ] The tray menu shows a submenu "Use real Caps Lock with" holding three checkable entries "Shift + CapsLock", "Ctrl + CapsLock" and "Alt + CapsLock", with check marks matching the saved choices (checked by hand).
- [ ] Choosing an entry flips its check mark and takes effect at once, and several can be checked together (checked by hand).
- [ ] The saved value names and the defaults are unchanged, so an earlier choice still shows after the update (checked by hand).
- [ ] README.md uses the same submenu title and entry names and explains them in plain words.
- [ ] `cargo build --release` and `cargo test` pass and the executable stays under 300 KB.

## Out of scope

- Any change to the hook, the settings module or the other menu entries.

## Technical shape

The tray module builds a popup submenu for the three entries the same way it builds the Start with Windows submenu, and attaches it to the main menu.

## Risks and unverified facts

- The new words are the assistant's; the owner may prefer others.

## Provenance

- Roadmap row R9 and the user's request of 2026-12-06.
