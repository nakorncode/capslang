---
work_item: 20261206-2155-readme
created: 2026-12-06T21:56:38+07:00
---

# Report: README with usage details

## Result

The repository now has a README.md that says what CapsLang does, links to the latest release page, explains every tray menu entry and the Start with Windows levels, and shows how to build from source. The link only works once the release exists, and no license is mentioned.

## Try it

1. Open README.md in the repository root.
2. Read the Tray menu section and compare it with the real menu of the program.
3. After the release is published, click the latest release link.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| README.md exists with every D1 part, no license part | read | Parts appear in order: what it does, Download, Using it, Tray menu, Build from source |
| Links to the latest release URL | read | Link present in the Download section |
| Every D3 setting appears under its tray menu name | read | Names match the strings in src/tray.rs exactly; defaults match src/main.rs (Enabled 1, modifiers 1, Startup 0) |
| Names cargo build --release and target\release\CapsLang.exe | read | Build from source section |
| `node .loom/validate.mjs check` passes | ran | evidence/checks.txt |

## Unsure choices

- D5: the README has no license part, because the order did not mention a license. If wrong, add a license file and one line later.

## Undo

Revert the single commit that adds README.md, or delete the branch before it is merged.

## Needs you

None.

## Lessons

None.
