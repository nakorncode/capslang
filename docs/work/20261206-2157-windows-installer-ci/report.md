---
work_item: 20261206-2157-windows-installer-ci
created: 2026-12-06T21:58:20+07:00
---

# Report: CI that builds a Windows installer

## Result

The repository now has an Inno Setup script and a GitHub workflow named build. On each push to main, pull request or manual run, the workflow tests the program, builds it, makes CapsLang-Setup-VERSION-win-x64.exe and uploads it as an artifact. The installer installs for the current user only, adds a Start menu shortcut and removes the startup value and saved settings on uninstall. Neither the installer nor the workflow has been run yet; the first GitHub run will prove them. The release page and version 1.0.0 are not done yet.

## Try it

1. After the repository is pushed to GitHub, open its Actions page and the build run.
2. Download the artifact and run the installer.
3. Check the Start menu entry and that CapsLang starts.
4. Uninstall it from Windows Settings and check the files are gone.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| installer/CapsLang.iss content | read | Read against Inno Setup 6 syntax; the compiler was not run. |
| Workflow triggers, runner, permissions, artifact upload | person | Read and correct in form, but only a GitHub run proves it: check the Actions page after the push. |
| Workflow reads the version and passes it to the script | person | Read and correct in form; the first GitHub run proves the extraction and the `/DMyAppVersion` define. |
| README note about Off before uninstalling | read | README.md, line after the startup paragraph. |
| `node .loom/validate.mjs check` passes | ran | evidence/full-check.txt. Full check run in this review: documents ok. The workflow has not run on GitHub yet. |

## Unsure choices

- D2: the installer is per-user and needs no administrator rights. If wrong, change one line of the script.
- D6: the uninstaller cannot remove a High or Highest scheduled task. The README tells users to choose Off first; the cost of being wrong is a stale task that points to a missing file.

## Undo

Revert the single commit of this work item, or delete the branch before it is merged.

## Needs you

The two workflow rows marked person above can only be proven on GitHub after the push. Check the build run on the Actions page.

## Lessons

Neither Inno Setup nor GitHub Actions could run on this machine, so the review read the files only. Run the first build as soon as the repository is on GitHub.
