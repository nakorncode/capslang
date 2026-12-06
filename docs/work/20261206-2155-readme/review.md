---
work_item: 20261206-2155-readme
created: 2026-12-06T22:10:00+07:00
base: ed53d3a17579390a575835a0c49d345a5e3ccec8
verdict: pass
---

# Review: README with usage details

## Checked

- Depth: light, because the only task owns README.md, a Markdown file, and the diff touches no auth, data handling, migrations or payments.
- Spec: every acceptance item and decision D1 to D5 checked against README.md; menu texts, defaults and level meanings checked against src/tray.rs, src/startup.rs, src/main.rs and src/settings.rs.
- Standards: AGENTS.md rules (English documents, loom layout) hold; no GLOSSARY.md exists.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| README.md exists with every D1 part, no license part | read | Parts appear in order: what it does, Download, Using it, Tray menu, Build from source |
| Links to the latest release URL | read | Link present in the Download section |
| Every D3 setting appears under its tray menu name | read | Names match the strings in src/tray.rs exactly; defaults match src/main.rs (Enabled 1, modifiers 1, Startup 0) |
| Names cargo build --release and target\release\CapsLang.exe | read | Build from source section |
| `node .loom/validate.mjs check` passes | ran | evidence/checks.txt |

## Findings

| # | Finding | Severity | Resolution |
|---|---|---|---|
| none | No inaccuracy found | | |

## Accepted debt

none
