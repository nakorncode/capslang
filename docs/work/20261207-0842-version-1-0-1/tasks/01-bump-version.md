---
id: 01
status: done
blocked_by: []
owns: [Cargo.toml, Cargo.lock]
verify: cargo build --release
test_first: false
---

# Set the version to 1.0.1

## Goal

The package version is 1.0.1.

## Acceptance

- [x] Cargo.toml and Cargo.lock show version 1.0.1.
- [x] `cargo build --release` passes.

## Notes

Edit the package version in the manifest only; the lock file follows from the build.

## Evidence

```text
$ cargo build --release
    Finished `release` profile [optimized] target(s) in 0.02s
exit 0
```

