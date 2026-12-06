---
id: 20261206-2207-mit-license
status: active
created: 2026-12-06T22:07:26+07:00
kind: chore
---

# MIT license

## Problem

The project is public and open source, but the repository has no license file, so by default nobody may legally reuse it. The user left the choice of license to the assistant.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | The license is MIT, with the copyright line "Copyright (c) 2026 NakornCode" | MIT is short, common for small tools and fits a public, open source program; the user said any license is fine | the user's words, 2026-12-06 (any license), assistant (MIT) |
| D2 | The text goes in a LICENSE file at the root, the Cargo manifest names it with the license field, and README.md gets a short License section at the end | The three places where a reader or a tool looks | assistant |

Withdrawn: dual licensing; a license header in each source file.

## Acceptance

- [ ] LICENSE exists with the standard MIT text and the copyright line of D1.
- [ ] Cargo.toml has the field license set to MIT, and `cargo build --release` still succeeds.
- [ ] README.md ends with a License section that links to LICENSE.
- [ ] `node .loom/validate.mjs check` passes.

## Out of scope

- The release, the version bump and the push.

## Technical shape

Three small text edits and no code.

## Risks and unverified facts

- The copyright holder name NakornCode is taken from the repository owner name; the owner may change it.

## Provenance

- Roadmap row R8, the user's answer in the review of proposed decisions on 2026-12-06.
