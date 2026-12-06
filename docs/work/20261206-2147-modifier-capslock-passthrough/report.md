---
work_item: 20261206-2147-modifier-capslock-passthrough
created: 2026-12-06T21:49:31+07:00
---

# Report: Shift, Ctrl or Alt plus CapsLock keeps the original CapsLock action

## Result

The tray menu now has three entries, one each for Shift, Ctrl and Alt. When a checked key is held while CapsLock is pressed, Windows toggles capital letters as usual; otherwise CapsLock changes the input language. All three are checked at first, and each choice is remembered. Startup options are not done yet.

## Try it

1. Build and start the program.
2. Right-click the tray icon and see the three entries checked.
3. Hold Shift and press CapsLock; capital letters toggle.
4. Uncheck the Shift entry and repeat; the language changes instead.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| Menu shows three entries with check marks matching saved choices, choosing one flips it | read | `show_menu` sets MF_CHECKED from the mask; `toggle_modifier` flips the bit. A person must open the menu and click each entry. |
| Held checked key plus CapsLock toggles capital letters, otherwise the language changes | person | By-hand check on Windows, including Alt (system key messages are handled in the hook by reading). |
| A choice survives a restart; no saved value means all three checked | read | `main.rs` reads each value with default 1 and the tray saves 1 or 0; a person must restart once to confirm. |
| `cargo test` passes including the decision function cases | ran | evidence/build-and-test.txt, evidence/task-01.md |
| `cargo build --release` succeeds, exe under 300 KB | ran | evidence/build-and-test.txt (110080 bytes) |

## Unsure choices

- D4: All three keys are checked by default
If wrong, holding Ctrl or Alt with CapsLock gives a normal CapsLock instead of a language change; one menu click fixes it.

## Undo

Revert the feature commit of this work item, or delete the branch before it is merged.

## Needs you

The row marked person above needs one hand run on Windows, including the Alt key. No other command is needed.

## Lessons

Holding CapsLock while releasing the modifier first can switch the language on key repeat; the review accepted this as rare. Check it during the hand run.
