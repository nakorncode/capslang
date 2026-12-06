---
id: 01
status: open
blocked_by: []
owns: [Cargo.toml, Cargo.lock, .github/workflows/release.yml]
verify: cargo build --release
test_first: false
---

# Version 1.0.0 and the release workflow

## Goal

The package is version 1.0.0 and a tag push builds the installer and publishes a release.

## Acceptance

- [ ] Cargo.toml and Cargo.lock show version 1.0.0.
- [ ] .github/workflows/release.yml is complete as described in the spec.
- [ ] `cargo build --release` passes.

## Notes

Text and configuration only; no Rust code.

## Evidence

