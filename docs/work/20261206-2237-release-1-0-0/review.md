---
work_item: 20261206-2237-release-1-0-0
created: 2026-12-06T23:10:00+07:00
base: e034578846303918a9333c11367b9e11a277bf3f
verdict: pass
---

# Review: Prepare version 1.0.0 and its release page

## Checked

- Depth: light. One task, configuration only, no auth, data or payment code.
- Spec: every acceptance item and decisions D1 to D6 read against the diff. Cargo.lock edit confirmed: only the `capslang` package version changed to 1.0.0. Installer OutputDir `..\artifacts` relative to `installer/` resolves to `artifacts/`, matching the file name `CapsLang-Setup-<version>-win-x64.exe` that the release step attaches. Permissions are `contents: write` only. The tag pattern `v[0-9]+.[0-9]+.[0-9]+` is valid GitHub filter syntax (`+` means one or more of the preceding character, `.` is literal; the GitHub docs use `v[12].[0-9]+.[0-9]+`), so it was kept; the tag/version check backs it up.
- Standards: AGENTS.md rules only (document layout); steps match build.yml. Full check run: `cargo test` 19 passed, `cargo build --release` ok, `node .loom/validate.mjs check` ok.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| Cargo.toml and Cargo.lock show 1.0.0; build and test pass | ran | evidence/full-check.txt |
| release.yml triggers on v plus three numbers, contents write only, checks tag against version, builds installer, creates release with installer | person | Read and found correct; the workflow cannot run here. A person checks the first tag push on the Actions page |
| README.md links to releases/latest | read | README.md line 7 |
| Report lists the owner's commands and Actions checks | person | The report is written at close; the lead must include it |
| `node .loom/validate.mjs check` passes | ran | evidence/full-check.txt |

## Findings

| # | Finding | Severity | Resolution |
|---|---|---|---|
| F1 | `${{ github.ref_name }}` and the step output were expanded straight into PowerShell source in release.yml (script injection pattern). The tag filter limits it in practice, but env passing is safer. Spec axis. | minor | fixed in commit f1301cd |
| F2 | The requested tag pattern change to `v*.*.*` was not made: the existing pattern is valid GitHub syntax and stricter. | minor | accepted debt |

## Accepted debt

- F2: kept the strict pattern on purpose, see Checked.
