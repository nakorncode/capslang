---
work_item: 20261207-0836-transparent-icon
created: 2026-12-07T09:30:00+07:00
base: 4794c07
verdict: pass
---

# Review: Transparent program icon

## Checked

- Depth: light. One task changes assets only, and no auth, data, migration or payment code is touched.
- Spec: the three acceptance items and decisions D1 to D3 were checked against the diff. Only `assets/capslang.ico` and `logos/capslang/exports` changed outside the work item and roadmap; no code or logo source changed.
- Standards: AGENTS.md rules hold (English documents, layout of the work item). `node .loom/validate.mjs check` passes. No GLOSSARY.md terms are involved.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| assets/capslang.ico holds the same seven sizes, and the corner pixel of its 256 and 32 pixel images has alpha 0 while the logo's own pixels are opaque | ran | evidence/icon-alpha.txt: 7 entries (16, 24, 32, 48, 64, 128, 256), offsets and sizes contiguous and ending at the file length, PNG payloads valid with color type 6, top-left alpha 0 and centre alpha 255 at every size |
| logos/capslang/exports holds transparent pictures of the chosen logo | ran | evidence/icon-alpha.txt: seven PNGs at the same sizes, color type 6, corner alpha 0, centre alpha 255 |
| `cargo build --release` passes and the executable shows the transparent icon (checked by hand in Explorer and the tray) | person | `cargo build --release` passed in this review; a person must look at the icon in Explorer and in the tray. No CapsLang program was started. |

## Findings

| # | Finding | Severity | Resolution |
|---|---|---|---|
| none | No findings | none | none |

## Accepted debt

none
