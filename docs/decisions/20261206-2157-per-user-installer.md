---
id: 20261206-2157-per-user-installer
status: in-force
superseded_by: none
created: 2026-12-06T21:57:11+07:00
work_item: 20261206-2157-windows-installer-ci
---

# The installer is per-user and needs no administrator rights

## Decision

The Inno Setup installer installs for the current user only. The uninstaller removes the program, its Run value and its settings key, but not a scheduled task made by High or Highest.

## Why

The program keeps its settings per user. The owner reviewed this choice.

## Consequences

README.md tells users to choose Off before uninstalling if they used High or Highest.
