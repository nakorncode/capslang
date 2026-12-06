---
id: 01
status: open
blocked_by: []
owns: [LICENSE, Cargo.toml, README.md]
verify: cargo build --release
test_first: false
---

# Add the MIT license

## Goal

The repository has an MIT license, named in the manifest and the README.

## Acceptance

- [ ] LICENSE holds the standard MIT text with "Copyright (c) 2026 NakornCode".
- [ ] Cargo.toml has `license = "MIT"` in the package section.
- [ ] README.md ends with a License section linking to LICENSE.

## Notes

Text and one manifest line only.

## Evidence

