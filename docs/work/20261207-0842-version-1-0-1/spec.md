---
id: 20261207-0842-version-1-0-1
status: active
created: 2026-12-07T08:42:53+07:00
kind: chore
---

# Version 1.0.1 for the transparent icon fix

## Problem

The 1.0.0 release shows a white square around the program icon. The icon is fixed in the repository, but a new release is needed to publish it, and the release workflow only publishes a tag that equals the package version. The package version must become 1.0.1 first.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | The package version becomes 1.0.1 in the Cargo manifest and its lock file | A patch release for a visual fix; the workflow reads the version from the manifest | the user's words, 2026-12-07 |
| D2 | Nothing is tagged or pushed by this work; the owner runs the tag and push commands listed in the report | Pushing and tagging stay with the owner | the user's words, 2026-12-07 |
| D3 | The old v1.0.0 tag and its release are left as they are | Moving a published tag would make the release page disagree with its commit | assistant |

Withdrawn: a changelog file; deleting or re-creating the v1.0.0 tag.

## Acceptance

- [ ] Cargo.toml and Cargo.lock show version 1.0.1, and `cargo build --release` and `cargo test` pass.
- [ ] The built executable carries file version 1.0.1.
- [ ] The report lists the exact commands the owner runs to push main and the tag v1.0.1, and the checks to make afterwards.
- [ ] `node .loom/validate.mjs check` passes.

## Out of scope

- Pushing, tagging and publishing; any code change.

## Technical shape

A version edit in two files; the build script embeds the manifest version into the executable resource by itself.

## Risks and unverified facts

- The release workflow has not run yet on GitHub, so the tag push is its first proof.

## Provenance

- Roadmap row R12 and the user's request of 2026-12-07.
