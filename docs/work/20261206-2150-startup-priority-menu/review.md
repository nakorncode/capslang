---
work_item: 20261206-2150-startup-priority-menu
created: 2026-12-06T22:00:00+07:00
base: b2384049e51230b8f429d317de28afc95c56fbbe
verdict: pass
---

# Review: Start with Windows at a chosen priority from the tray menu

## Checked

- Depth: light. Two tasks, but the diff touches only startup code, with no auth, data or payment paths; reviewed with extra care for elevation and temp files at the owner's request.
- Spec: every acceptance item and decision D1 to D8 read against `src/startup.rs` and `src/tray.rs`; `cargo test` (19 passed), `cargo build --release` (219 KB) and `node .loom/validate.mjs check` run. `startup::apply` was not run, as instructed.
- Standards: AGENTS.md has no code rules beyond the loom layout; GLOSSARY.md terms are not misused.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| Menu shows the Start with Windows submenu, one level marked | person | Read: `show_menu` builds it from the saved `Startup` value; a person must open the tray menu |
| Low writes the Run value, Off removes it | person | Read: `set_run_key` and `clear_run_key` are correct; a person must inspect the Run key |
| High and Highest create the task; XML has run level, priority, no limit, no battery stop | person | XML content is proven by tests (task 01); the single elevation prompt needs a person |
| Switching leaves one entry; cancel keeps the old choice | person | By hand; code reads correctly (level saved only when `apply` is true) |
| After sign-out and in, the program runs at each level | person | Sign out and in at each level |
| `cargo test` passes, release build under 300 KB | ran | evidence/full-check.txt |

## Findings

| # | Finding | Severity | Resolution |
|---|---|---|---|
| F1 | Standards/Spec (security): the XML was written to a fixed, user-writable temp path and read later by the elevated `schtasks`, so a non-elevated process could swap it and get an elevated task (`src/startup.rs` `create_task`). Now a per-process name, `create_new`, content compared and a read guard handle that denies write and delete while the elevated tool runs | blocking | fixed in commit 153cd85 |
| F2 | `set_run_key` ignored registry failures, so Low reported success and the menu showed a level that was not applied | blocking | fixed in commit 153cd85 |
| F3 | Task 01 asked for `has_run_key` and a module `allow(dead_code)`; neither exists, and nothing uses `has_run_key` | minor | accepted debt |
| F4 | `task_exists` runs unelevated; if a query fails for access reasons, an old task is treated as absent and may coexist with a Run key. The elevated apply also blocks the UI thread, which owns the keyboard hook, during the prompt (suspected) | minor | proposal: query via the elevated call or treat a failed query as unknown; run apply on a worker thread. Beyond the spec |

## Accepted debt

- F3: `has_run_key` is unused, so adding it would only create dead code.
