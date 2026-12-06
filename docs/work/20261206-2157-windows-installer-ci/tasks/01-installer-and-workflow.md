---
id: 01
status: done
blocked_by: []
owns: [installer/CapsLang.iss, .github/workflows/build.yml, README.md, .gitignore]
verify: none
test_first: false
---

# Installer script, build workflow and README note

## Goal

Pushing to main builds CapsLang-Setup-VERSION-win-x64.exe on GitHub and uploads it as an artifact.

## Acceptance

- [x] installer/CapsLang.iss is complete as described in the spec.
- [x] .github/workflows/build.yml is complete as described in the spec.
- [x] README.md has the note about choosing Off before uninstalling.

## Notes

Text and configuration only; no Rust.

## Evidence

No per-task run; the review's full check proves this task.

