---
work_item: 20261206-2157-windows-installer-ci
created: 2026-12-06T22:30:00+07:00
base: 6b73eea68c95c40cc01351aa930affd1e4f11f6a
verdict: pass
---

# Review: CI that builds a Windows installer

## Checked

- Depth: light. One task, text and configuration only, no auth, data or payment paths.
- Spec: every acceptance item and decision D1 to D6 read against installer/CapsLang.iss, .github/workflows/build.yml, README.md and .gitignore. AppMutex `Local\CapsLang` matches the mutex in src/main.rs. The Run value `CapsLang` and the key `Software\CapsLang` match src/startup.rs and src/settings.rs. The version regexp matches `version = "0.1.0"` in the package table of Cargo.toml, the first such line. OutputDir `..\artifacts` resolves to the repository's artifacts folder, which .gitignore covers, and the artifact glob matches the output name. The ISCC path is the one choco's innosetup package installs. The script's source `target\release\CapsLang.exe` matches the bin name.
- Standards: AGENTS.md and GLOSSARY.md were read; no rule broken, no smell found.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| installer/CapsLang.iss content | read | Read against Inno Setup 6 syntax; the compiler was not run. |
| Workflow triggers, runner, permissions, artifact upload | person | Read and correct in form, but only a GitHub run proves it: check the Actions page after the push. |
| Workflow reads the version and passes it to the script | person | Read and correct in form; the first GitHub run proves the extraction and the `/DMyAppVersion` define. |
| README note about Off before uninstalling | read | README.md, line after the startup paragraph. |
| `node .loom/validate.mjs check` passes | ran | evidence/full-check.txt. Full check run in this review: documents ok. The workflow has not run on GitHub yet. |

## Findings

| # | Finding | Severity | Resolution |
|---|---|---|---|
| F1 | None found in the diff. Residual risk: the Inno script and the workflow are unrun, and the choco install and ISCC path are unproven on the runner. | minor | accepted debt |

## Accepted debt

- The installer build and the workflow are unrun; the first GitHub run proves them (spec risk section).
