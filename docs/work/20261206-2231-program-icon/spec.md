---
id: 20261206-2231-program-icon
status: active
created: 2026-12-06T22:31:41+07:00
kind: feature
---

# CapsLang logo as the program icon

## Problem

The program shows the stock Windows application icon in the tray, on the executable file and in the installer. The owner chose a logo, the speech bubble with a caps arrow in a single flat color, and wants it used everywhere the program shows an icon.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | The flat bubble logo is the only icon: the tray icon, the executable file icon and the installer icon | The user chose this logo and asked for it as the program icon | the user's words, 2026-12-06 |
| D2 | The logo variants made for the choice are kept in the repository under the logos folder, and the chosen file is the source of the icon | Keeps the design source next to the program | assistant |
| D3 | One icon file in the assets folder holds the sizes 16, 24, 32, 48, 64, 128 and 256, each rendered from the vector source | Windows picks the size it needs for the tray, the file list and the installer | assistant |
| D4 | The executable carries the icon as a resource added at build time by a build-only helper crate; the tray loads that resource at the small icon size; the installer script names the icon file | Adds no runtime dependency, in line with the minimal-technique decision of the first work item | assistant |
| D5 | If the build tool cannot embed the 256 size, that size is dropped rather than adding another tool | Keeps the build simple | assistant |

Withdrawn: a separate dark-background icon; a generated icon at build time.

## Acceptance

- [ ] assets/capslang.ico exists and holds the sizes of D3.
- [ ] The built executable shows the logo as its file icon (checked by hand in Explorer).
- [ ] The tray icon is the logo, sharp at the small size (checked by hand).
- [ ] The installer script uses the icon file for the installer and the uninstall entry.
- [ ] `cargo build --release` and `cargo test` pass, the executable stays under 300 KB with no new runtime dependency, and CI needs no new tool.

## Out of scope

- Changing the logo, a trademark check, and the release.

## Technical shape

An icon file built from the vector source, a build script that adds it as resource 1, and a change in the tray module from the stock icon to loading resource 1 at the small icon size.

## Risks and unverified facts

- The resource compiler on the CI runner has not been run for this project; the first GitHub build proves it.
- No trademark or reverse image search has been done for the logo.

## Provenance

- Roadmap row R10, the logo files in the logos folder, and the user's choice of 2026-12-06.
