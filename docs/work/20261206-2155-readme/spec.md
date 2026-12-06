---
id: 20261206-2155-readme
status: done
created: 2026-12-06T21:55:47+07:00
kind: chore
---

# README with usage details

## Problem

A visitor to the repository cannot tell what CapsLang does, how to get it or how to use its tray menu. The program has no documentation.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | One README.md at the repository root, in English, short, with these parts in order: what it does, download, using it, the tray menu settings, building from source, license | The program is tiny, so a short page is enough | assistant |
| D2 | The download link points to the latest release page of the repository, https://github.com/nakorncode/capslang/releases/latest, and names a Windows installer | The user asked for a release page with a download link on the README | the user's words, 2026-12-06 |
| D3 | The page describes only what exists: CapsLock changes the input language; Enabled; Shift, Ctrl and Alt plus CapsLock keep the normal action; Start with Windows at Off, Low, High and Highest, with the plain meaning of each level | Nothing is promised beyond the finished work items | assistant |
| D4 | The page states honestly that the elevated levels show one Windows permission prompt and that Highest is the level that also works in administrator windows | The user should know before choosing | assistant |
| D5 | A license file is added to the repository and the README names it; the user left the choice of license to the assistant because the project is public and open source | A license is the owner's choice and is outside the order | changed by the user, 2026-12-06 |

Withdrawn: screenshots, a changelog, badges.

## Acceptance

- [x] README.md exists at the root and every part named in D1 is present, apart from the license part removed by D5.
- [x] README.md links to https://github.com/nakorncode/capslang/releases/latest.
- [x] Every setting named in D3 appears in README.md under the same name as in the tray menu.
- [x] README.md names the build command (cargo build --release) and the output file (target\release\CapsLang.exe).
- [x] `node .loom/validate.mjs check` passes.

## Out of scope

- The installer, the CI workflow, the release page itself and any license.

## Technical shape

One Markdown file, no code other than shell commands in fenced blocks.

## Risks and unverified facts

- The release page does not exist until the release work item and the owner's push are done; the link works only after that.

## Provenance

- Roadmap row R5 and the user's direction of 2026-12-06.
