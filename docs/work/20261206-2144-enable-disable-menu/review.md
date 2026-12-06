---
work_item: 20261206-2144-enable-disable-menu
created: 2026-12-06T21:55:00+07:00
base: 45f26f9
verdict: pass
---

# Review: Enable or disable CapsLang from the tray menu

## Checked

- Depth: light, one task changes code and the diff touches no auth, data handling, migrations or payments.
- Spec: every acceptance item and decisions D1 to D4 checked against `git diff 45f26f9`.
- Standards: AGENTS.md (loom layout) and the smell baseline; no GLOSSARY.md exists.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| Menu shows Enabled with a check mark, choosing it toggles the check mark | person | Read: `show_menu` adds MF_CHECKED from `keyboard::is_enabled()` and `WM_COMMAND` flips it; a person must open the tray menu and toggle it. |
| While disabled, CapsLock toggles capital letters as normal | person | Read: the hook skips all handling when the flag is false; a person must press CapsLock while disabled. |
| After choosing Disabled and restarting, it starts disabled; no saved value starts enabled | person | Read: `main` calls `settings::get("Enabled", 1)` and the toggle calls `settings::set`; a person must restart the program after disabling it. |
| `cargo test` passes, including a settings round trip and a missing-name default | ran | task 01 |
| `cargo build --release` succeeds and the exe is under 300 KB | ran | task 01 |

## Findings

| # | Finding | Severity | Resolution |
|---|---|---|---|
| none | No findings. The full check passed: `cargo test` (6 passed), `cargo build --release` (109568 byte exe), `node .loom/validate.mjs check`. | minor | accepted debt |

## Accepted debt

none
