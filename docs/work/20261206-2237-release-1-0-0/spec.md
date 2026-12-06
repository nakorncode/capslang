---
id: 20261206-2237-release-1-0-0
status: active
created: 2026-12-06T22:37:05+07:00
kind: feature
---

# Prepare version 1.0.0 and its release page

## Problem

The program is ready for its first public release, but its version is still 0.1.0 and nothing publishes a download page. The owner wants to push the repository to nakorncode/capslang as version 1.0.0 and have a release page where the Windows installer can be downloaded, linked from the README.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | The package version becomes 1.0.0 in the Cargo manifest and its lock file; the installer file name and the executable file version follow it | One source of truth, already used by the build workflow | the user's words, 2026-12-06 |
| D2 | A second workflow named release runs when a tag like v1.0.0 is pushed, with write permission for contents only; it runs the tests, builds the executable and the installer as the build workflow does, and creates the GitHub release with the installer attached and generated release notes | Publishing a release is a separate, privileged step, kept apart from the read-only build workflow | assistant |
| D3 | The release workflow stops before publishing when the tag, without the leading v, differs from the package version | Prevents a release whose file name and tag disagree | assistant |
| D4 | The release is created with the GitHub command line tool that is preinstalled on the runner, using the built-in token | No third-party action to trust and no secret to store | assistant |
| D5 | The README already links to the latest release page; the work adds nothing there, and the owner pushes the repository, which this work never does | The order says prepare the push; pushes and remote creation stay with the owner | the user's words, 2026-12-06 |
| D6 | The release is not marked as a pre-release, because the owner asked for version 1.0.0 | Matches the stated version | proposed by assistant: the program has not yet been run on a real tag build, so a pre-release is also plausible; if wrong, edit one flag |

Withdrawn: a changelog file; signing the installer; publishing from a local machine.

## Acceptance

- [ ] Cargo.toml and Cargo.lock show version 1.0.0 and `cargo build --release` and `cargo test` pass.
- [ ] .github/workflows/release.yml triggers on tags matching v followed by three numbers, grants contents write only, checks that the tag matches the package version, builds the installer, and creates the release with the installer file attached.
- [ ] README.md still links to https://github.com/nakorncode/capslang/releases/latest.
- [ ] The report lists the exact commands the owner runs to add the remote, push main and push the tag v1.0.0, and the checks to make on the Actions page afterwards.
- [ ] `node .loom/validate.mjs check` passes.

## Out of scope

- Adding the remote, pushing, tagging and opening the release; these are the owner's steps.

## Technical shape

A version edit in two files and a new workflow file that repeats the build steps of the existing one, then a release step.

## Risks and unverified facts

- The release workflow cannot be run on this machine; the first tag push proves it, together with the build workflow and the installer script.
- No trademark or image search has been done for the logo.

## Provenance

- Roadmap row R7 and the user's direction of 2026-12-06.
