---
work_item: 20261206-2147-modifier-capslock-passthrough
created: 2026-12-06T22:10:00+07:00
base: 967694a
verdict: pass
---

# Review: Shift, Ctrl or Alt plus CapsLock keeps the original CapsLock action

## Checked

- Depth: light, one task changes code and the diff touches no auth, data handling, migrations or payments.
- Spec: every acceptance item and decision D1 to D5 read against `src/keyboard.rs`, `src/tray.rs` and `src/main.rs`. The hook was read for a stale pass flag, Alt system key messages and the enabled flag.
- Standards: AGENTS.md only holds loom rules; no GLOSSARY.md. Smell baseline applied; nothing found.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| Menu shows three entries with check marks matching saved choices, choosing one flips it | read | `show_menu` sets MF_CHECKED from the mask; `toggle_modifier` flips the bit. A person must open the menu and click each entry. |
| Held checked key plus CapsLock toggles capital letters, otherwise the language changes | person | By-hand check on Windows, including Alt (system key messages are handled in the hook by reading). |
| A choice survives a restart; no saved value means all three checked | read | `main.rs` reads each value with default 1 and the tray saves 1 or 0; a person must restart once to confirm. |
| `cargo test` passes including the decision function cases | ran | evidence/build-and-test.txt, task 01 |
| `cargo build --release` succeeds, exe under 300 KB | ran | evidence/build-and-test.txt (110080 bytes) |

## Findings

| # | Finding | Severity | Resolution |
|---|---|---|---|
| F1 | `src/keyboard.rs` hook: a key repeat of a passed CapsLock press, with the modifier released first, rewrites the pass flag to false, so the repeat switches language and the release is swallowed. Rare; keeping the flag sticky instead would leave a stale flag when the remap is turned off during a hold. | minor | accepted debt |

Stale flag, Alt system key messages and the enabled flag interplay were checked and hold: every key down rewrites the flag, WM_SYSKEYDOWN and WM_SYSKEYUP count as down and up, and a release while disabled passes untouched.

## Accepted debt

- F1: rare key repeat edge; the alternative is a worse stale flag.
