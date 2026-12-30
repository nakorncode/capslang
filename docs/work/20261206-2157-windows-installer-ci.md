---
status: done
created: 2026-12-06T21:57:11+07:00
---

# CI that builds a Windows installer

## Problem

Users need a single installer file to download, and the maintainer needs it built the same way every time. Today there is only a build from source by hand.

## Decisions

| # | Decision | Why |
|---|---|---|
| D1 | The installer is made with Inno Setup from one script in the installer folder | Inno Setup is the usual tool for a small Windows program, installs on the CI runner with one command, and needs no project dependency |
| D2 | The installer is per-user: it installs under the user's program folder, needs no administrator rights, adds a Start menu shortcut and offers to start the program at the end | The program keeps its settings per user and has no driver or service; no prompt makes install friendlier. Source: reviewed by the user, 2026-12-06 |
| D3 | The installer file is named CapsLang-Setup-VERSION-win-x64.exe, where the version is read from the package version in the Cargo manifest at build time | One source of truth for the version |
| D4 | One GitHub workflow named build runs on push to main, on pull requests and by hand; on a Windows runner it runs the tests, builds the release executable, installs Inno Setup, builds the installer and uploads it as a workflow artifact | The release work item adds the tag and release step on top of this build |
| D5 | The uninstaller removes the program files, the CapsLang value of the Run key and the CapsLang settings key of the current user | Leaves no stray startup entry or settings from the Low level |
| D6 | The uninstaller does not delete a scheduled task made by the High or Highest levels, because that needs administrator rights; the README tells users to choose Off first | The uninstaller runs without rights by D2; a stale task is harmless but should be avoidable. Source: reviewed by the user, 2026-12-06 |

Withdrawn: a portable zip; code signing; an auto-update.

## Done when

- [x] `installer/CapsLang.iss` exists, takes the version as a define, installs CapsLang.exe, adds a Start menu shortcut and an optional run-after-install, and removes the Run value and the settings key on uninstall.
- [ ] `.github/workflows/build.yml` runs on push to main, pull request and workflow dispatch, on a Windows runner, with read-only permissions, and uploads the installer as an artifact.
- [ ] The workflow reads the version from the Cargo manifest and passes it to the installer script.
- [x] README.md tells the user to choose Off in Start with Windows before uninstalling if they used High or Highest.
- [x] The loom document check of that time passes. The workflow has not run on GitHub yet, which the report says plainly.

## Result

The repository now has an Inno Setup script and a GitHub workflow named build. On each push to main, pull request or manual run, the workflow tests the program, builds it, makes CapsLang-Setup-VERSION-win-x64.exe and uploads it as an artifact. The installer installs for the current user only, adds a Start menu shortcut and removes the startup value and saved settings on uninstall. Neither the installer nor the workflow has been run yet; the first GitHub run will prove them. The release page and version 1.0.0 are not done yet.

- read: installer/CapsLang.iss content
- person: Workflow triggers, runner, permissions, artifact upload
- person: Workflow reads the version and passes it to the script
- read: README note about Off before uninstalling
- ran: The loom document check of that time passes

Left for the owner when the work closed:

The two workflow rows marked person above can only be proven on GitHub after the push. Check the build run on the Actions page.

Commits: 13abf98.
