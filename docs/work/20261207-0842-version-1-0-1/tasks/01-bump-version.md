---
id: 01
status: open
blocked_by: []
owns: [Cargo.toml, Cargo.lock]
verify: cargo build --release
test_first: false
---

# Set the version to 1.0.1

## Goal

The package version is 1.0.1.

## Acceptance

- [ ] Cargo.toml and Cargo.lock show version 1.0.1.
- [ ] `cargo build --release` passes.

## Notes

Edit the package version in the manifest only; the lock file follows from the build.

## Evidence

