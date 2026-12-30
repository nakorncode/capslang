---
status: done
created: 2026-12-06T21:47:13+07:00
---

# Shift, Ctrl or Alt plus CapsLock keeps the original CapsLock action

## Problem

Once CapsLock changes the input language, the user can no longer turn capital letters on or off. They want a way to still do it, by holding Shift, Ctrl or Alt together with CapsLock, and they want to choose which of those keys count.

## Decisions

| # | Decision | Why |
|---|---|---|
| D1 | The tray menu gets three checkable entries, one each for Shift, Ctrl and Alt, saying that the key plus CapsLock keeps the normal CapsLock action | The user asked to set this from the tray menu. Source: the user's words, 2026-12-06 |
| D2 | When a checked key is held as CapsLock goes down, the hook lets both that press and its release through untouched, so Windows toggles capital letters itself | No fake key events are needed, which keeps the code small |
| D3 | The three choices are saved as number values with the settings module of the previous work item, read at start | Same storage as the enabled flag |
| D4 | All three keys are checked by default | The user listed all three as options, and holding a modifier with CapsLock is never needed for switching the language, so the defaults cost nothing; a user who dislikes one unchecks it. Source: reviewed by the user, 2026-12-06 |
| D5 | The decision of whether a press passes through is a pure function of the saved choices and the held keys, so tests can cover it | The hook itself cannot be tested without a keyboard |

Withdrawn: a single combined option; custom key combinations.

## Done when

- [ ] The menu shows three entries for Shift, Ctrl and Alt with check marks matching the saved choices, and choosing one flips it.
- [ ] With an entry checked, holding that key and pressing CapsLock toggles capital letters; without it, the language changes (checked by hand).
- [ ] A choice survives a restart; with no saved value all three are checked.
- [ ] `cargo test` passes, including the pure decision function for each key alone, no key held, and a held key that is not checked.
- [ ] `cargo build --release` succeeds and the executable stays under 300 KB.

## Result

The tray menu now has three entries, one each for Shift, Ctrl and Alt. When a checked key is held while CapsLock is pressed, Windows toggles capital letters as usual; otherwise CapsLock changes the input language. All three are checked at first, and each choice is remembered. Startup options are not done yet.

- read: Menu shows three entries with check marks matching saved choices, choosing one flips it
- person: Held checked key plus CapsLock toggles capital letters, otherwise the language changes
- read: A choice survives a restart; no saved value means all three checked
- ran: `cargo test` passes including the decision function cases
- ran: `cargo build --release` succeeds, exe under 300 KB

Left for the owner when the work closed:

The row marked person above needs one hand run on Windows, including the Alt key. No other command is needed.

Commits: 1ee8ff1.
