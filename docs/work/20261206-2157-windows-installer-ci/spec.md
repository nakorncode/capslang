---
id: 20261206-2157-windows-installer-ci
status: active
created: 2026-12-06T21:57:11+07:00
kind: feature
---

# CI that builds a Windows installer

## Problem

Users need a single installer file to download, and the maintainer needs it built the same way every time. Today there is only a build from source by hand.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | The installer is made with Inno Setup from one script in the installer folder | Inno Setup is the usual tool for a small Windows program, installs on the CI runner with one command, and needs no project dependency | assistant |
| D2 | The installer is per-user: it installs under the user's program folder, needs no administrator rights, adds a Start menu shortcut and offers to start the program at the end | The program keeps its settings per user and has no driver or service; no prompt makes install friendlier | proposed by assistant: a per-machine install is also plausible; if wrong, change one line of the script |
| D3 | The installer file is named CapsLang-Setup-VERSION-win-x64.exe, where the version is read from the package version in the Cargo manifest at build time | One source of truth for the version | assistant |
| D4 | One GitHub workflow named build runs on push to main, on pull requests and by hand; on a Windows runner it runs the tests, builds the release executable, installs Inno Setup, builds the installer and uploads it as a workflow artifact | The release work item adds the tag and release step on top of this build | assistant |
| D5 | The uninstaller removes the program files, the CapsLang value of the Run key and the CapsLang settings key of the current user | Leaves no stray startup entry or settings from the Low level | assistant |
| D6 | The uninstaller does not delete a scheduled task made by the High or Highest levels, because that needs administrator rights; the README tells users to choose Off first | The uninstaller runs without rights by D2; a stale task is harmless but should be avoidable | proposed by assistant: could instead make the uninstaller elevated; the cost of being wrong is a stale task that points to a missing file |

Withdrawn: a portable zip; code signing; an auto-update.

## Acceptance

- [ ] `installer/CapsLang.iss` exists, takes the version as a define, installs CapsLang.exe, adds a Start menu shortcut and an optional run-after-install, and removes the Run value and the settings key on uninstall.
- [ ] `.github/workflows/build.yml` runs on push to main, pull request and workflow dispatch, on a Windows runner, with read-only permissions, and uploads the installer as an artifact.
- [ ] The workflow reads the version from the Cargo manifest and passes it to the installer script.
- [ ] README.md tells the user to choose Off in Start with Windows before uninstalling if they used High or Highest.
- [ ] `node .loom/validate.mjs check` passes. The workflow has not run on GitHub yet, which the report says plainly.

## Out of scope

- The release page, the tag step, the version bump to 1.0.0 and the push, which are the release work item.

## Technical shape

An installer script with a version define, a files section that takes the release executable, a shortcuts section, a registry section that deletes the two entries on uninstall and a run section for the optional launch. A workflow with one Windows job: checkout, Rust toolchain, test, release build, version extraction, Inno Setup install, installer build, artifact upload.

## Risks and unverified facts

- Neither Inno Setup nor the workflow could be run on this machine; the first GitHub run proves them. The owner checks the Actions page after pushing.

## Provenance

- Roadmap row R6 and the user's direction of 2026-12-06.
