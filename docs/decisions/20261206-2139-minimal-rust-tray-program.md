---
id: 20261206-2139-minimal-rust-tray-program
status: in-force
superseded_by: none
created: 2026-12-06T21:39:15+07:00
work_item: 20261206-2139-capslock-language-switch
---

# CapsLang stays a minimal Rust tray program with no runtime dependency beyond the Windows bindings

## Decision

CapsLang is one per-user Rust executable with a notification-area icon, not a Windows service. The only runtime dependency is the raw Windows bindings crate (`windows-sys`). A build-only helper may embed resources. The release executable stays under 300 KB.

## Why

The owner asked for the most minimal technique. A low-level keyboard hook works only inside the signed-in user's desktop session, which rules out a service. Tray, serialization and runtime crates were rejected.

## Consequences

A new feature uses the Windows API directly and adds no runtime crate without the owner changing this.
