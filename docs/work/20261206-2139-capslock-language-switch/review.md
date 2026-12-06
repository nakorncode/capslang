---
work_item: 20261206-2139-capslock-language-switch
created: 2026-12-06T21:55:00+07:00
base: 879d848
verdict: pass
---

# Review: CapsLock changes the input language

## Checked

- Depth: deep by the rule (two tasks change code), but the owner asked for a single-reader pass on a ~200-line change; one reader covered both headings.
- Spec: all six acceptance items and decisions D1 to D8 checked against `src/main.rs`, `src/keyboard.rs`, `src/tray.rs` and `Cargo.toml`. D1 to D8 hold in the code.
- Standards: AGENTS.md has only loom document rules, no code rules, and there is no GLOSSARY.md. The smell baseline was applied; no smell worth a finding beyond F1 and F2.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| `cargo build --release` succeeds, executable under 300 KB | ran | Release build finished; CapsLang.exe is 108544 bytes (about 106 KB). task 02; size in evidence/dependencies-and-size.txt. |
| Only dependency is the raw Windows bindings crate | ran | evidence/dependencies-and-size.txt (windows-sys 0.101.0 only). |
| `cargo test` passes, including wrap, unknown current, one layout, none | ran | `cargo test` in this review: 4 passed, 0 failed. task 01 (red then green). |
| CapsLock changes the input language and does not toggle capitals | person | Needs a machine with two layouts. Read: hook swallows key down and up of VK_CAPITAL, posts the forward change request, falls back to the layout list. |
| Tray icon shown, right-click menu has Exit, Exit closes and removes the icon | person | Needs a desktop session. Read: the menu has one Exit entry; Exit deletes the icon and posts quit. |
| A second copy exits at once and leaves one icon | person | Needs two launches by hand. Read: a named mutex is created and the process returns on ERROR_ALREADY_EXISTS, before the hook and the tray. |

## Findings

| # | Finding | Severity | Resolution |
|---|---|---|---|
| F1 | `src/keyboard.rs` hook_proc swallows CapsLock events injected by other programs too (no LLKHF_INJECTED check). Another tool that sends CapsLock would trigger a language switch. Beyond the spec: no decision requires it. | minor | proposal |
| F2 | `src/main.rs` exits silently when the hook install fails, so the user sees no icon and no message. Beyond the spec (logging is out of scope). | minor | proposal |

## Accepted debt

none
