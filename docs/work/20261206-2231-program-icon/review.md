---
work_item: 20261206-2231-program-icon
created: 2026-12-06T22:50:00+07:00
base: 0a150921eabfcb1061b7e4f1705aa5d9e725eeab
verdict: pass
---

# Review: CapsLang logo as the program icon

## Checked

- Depth: light. Task 01 owns only assets and logos; only task 02 changes code, and the diff touches no auth, data, migration or payment path.
- Spec: every acceptance item and decision D1 to D5 checked. The ICO was read byte by byte: 7 entries (16, 24, 32, 48, 64, 128, 256), 32 bpp, valid PNG signatures and IHDR sizes, IEND ends, offsets and sizes consistent, last payload ends at the file length (7887). build.rs runs winres only when the target OS is windows and embeds the icon as resource 1. tray.rs loads resource 1 with LoadImageW at SM_CXSMICON and SM_CYSMICON and falls back to the stock icon on a null handle. `cargo tree --edges normal` shows only windows-sys; winres is a build-dependency. SetupIconFile `..\assets\capslang.ico` is right relative to installer/. The logos folder holds 180 KB of SVGs and PNG previews with no secrets.
- Standards: AGENTS.md has only loom rules; no GLOSSARY.md. No smells found. Full check: `cargo test` (19 passed), `cargo build --release` (exe 228352 bytes, under 300 KB), `node .loom/validate.mjs check` ok.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| assets/capslang.ico exists and holds the sizes of D3 | ran | task 01 |
| The built executable shows the logo as its file icon | person | Open target\release\CapsLang.exe in Explorer and confirm the bubble logo |
| The tray icon is the logo, sharp at the small size | person | Run the program and look at the notification area; not started in this review |
| The installer script uses the icon file for the installer and the uninstall entry | read | SetupIconFile added; UninstallDisplayIcon already points at the exe, which carries the icon |
| `cargo build --release` and `cargo test` pass, exe under 300 KB, no new runtime dependency, CI needs no new tool | ran | task 02 and this review's full check |

## Findings

| # | Finding | Severity | Resolution |
|---|---|---|---|
| F1 | src/tray.rs: icon_data calls load_icon on every call (add and delete), so each LoadImageW handle is never passed to DestroyIcon. It is a tiny leak, and the process exits right after the delete. Fix by caching the handle in a static. | minor | proposal (beyond the spec; harmless) |

## Accepted debt

none
