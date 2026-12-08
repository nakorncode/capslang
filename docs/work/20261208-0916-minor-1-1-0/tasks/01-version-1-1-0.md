---
id: 01
status: done
blocked_by: []
owns: [Cargo.toml, Cargo.lock]
---

# Set the package version to 1.1.0

## Goal

The package version is 1.1.0, so a tag v1.1.0 passes the release workflow check.

## Acceptance

- [x] Cargo.toml has `version = "1.1.0"` and Cargo.lock lists capslang 1.1.0.
- [x] `cargo test --release` passes; output is written to a file and its totals are read from it.

## Notes

Ran `cargo test --release`: totals in the scratchpad file test01.txt (see result lines). Build exit 0.

Only the version line changes. Do not touch other dependencies.
