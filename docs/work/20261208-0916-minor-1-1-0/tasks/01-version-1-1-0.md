---
id: 01
status: open
blocked_by: []
owns: [Cargo.toml, Cargo.lock]
---

# Set the package version to 1.1.0

## Goal

The package version is 1.1.0, so a tag v1.1.0 passes the release workflow check.

## Acceptance

- [ ] Cargo.toml has `version = "1.1.0"` and Cargo.lock lists capslang 1.1.0.
- [ ] `cargo test --release` passes; output is written to a file and its totals are read from it.

## Notes

Only the version line changes. Do not touch other dependencies.
