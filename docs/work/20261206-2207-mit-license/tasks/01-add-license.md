---
id: 01
status: done
blocked_by: []
owns: [LICENSE, Cargo.toml, README.md]
verify: cargo build --release
test_first: false
---

# Add the MIT license

## Goal

The repository has an MIT license, named in the manifest and the README.

## Acceptance

- [x] LICENSE holds the standard MIT text with "Copyright (c) 2026 NakornCode".
- [x] Cargo.toml has `license = "MIT"` in the package section.
- [x] README.md ends with a License section linking to LICENSE.

## Notes

Text and one manifest line only.

## Evidence

```text
$ cargo build --release
    Finished `release` profile [optimized] target(s) in 0.01s
exit 0
```

