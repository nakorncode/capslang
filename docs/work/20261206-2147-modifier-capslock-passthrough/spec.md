---
id: 20261206-2147-modifier-capslock-passthrough
status: active
created: 2026-12-06T21:47:13+07:00
kind: feature
---

# Shift, Ctrl or Alt plus CapsLock keeps the original CapsLock action

## Problem

Once CapsLock changes the input language, the user can no longer turn capital letters on or off. They want a way to still do it, by holding Shift, Ctrl or Alt together with CapsLock, and they want to choose which of those keys count.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | The tray menu gets three checkable entries, one each for Shift, Ctrl and Alt, saying that the key plus CapsLock keeps the normal CapsLock action | The user asked to set this from the tray menu | the user's words, 2026-12-06 |
| D2 | When a checked key is held as CapsLock goes down, the hook lets both that press and its release through untouched, so Windows toggles capital letters itself | No fake key events are needed, which keeps the code small | assistant |
| D3 | The three choices are saved as number values with the settings module of the previous work item, read at start | Same storage as the enabled flag | assistant |
| D4 | All three keys are checked by default | The user listed all three as options, and holding a modifier with CapsLock is never needed for switching the language, so the defaults cost nothing; a user who dislikes one unchecks it | proposed by assistant: a real toss-up, since only Shift is the common habit; wrong means a surprise normal CapsLock when Ctrl or Alt is held, fixed by one menu click |
| D5 | The decision of whether a press passes through is a pure function of the saved choices and the held keys, so tests can cover it | The hook itself cannot be tested without a keyboard | assistant |

Withdrawn: a single combined option; custom key combinations.

## Acceptance

- [ ] The menu shows three entries for Shift, Ctrl and Alt with check marks matching the saved choices, and choosing one flips it.
- [ ] With an entry checked, holding that key and pressing CapsLock toggles capital letters; without it, the language changes (checked by hand).
- [ ] A choice survives a restart; with no saved value all three are checked.
- [ ] `cargo test` passes, including the pure decision function for each key alone, no key held, and a held key that is not checked.
- [ ] `cargo build --release` succeeds and the executable stays under 300 KB.

## Out of scope

- Startup settings, a custom icon, other key combinations.

## Technical shape

The keyboard module keeps a small bit mask of the checked keys and a pure function that says whether a CapsLock press passes through, given the mask and which of the three keys are held. The hook remembers that a press passed through so that the matching release passes too, even if the modifier was let go first. The tray module adds the three entries and saves a flip.

## Risks and unverified facts

- Holding Alt makes Windows send system key messages; the hook must treat them like normal ones. This is settled by the by-hand check.

## Provenance

- Roadmap row R3 and the user's direction of 2026-12-06.
