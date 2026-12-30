---
id: 20261206-2150-startup-levels
status: in-force
superseded_by: none
created: 2026-12-06T21:50:13+07:00
work_item: 20261206-2150-startup-priority-menu
---

# Start with Windows offers Off, Low, High and Highest, with at most one startup entry

## Decision

Low is the Run key of the current user. High is a sign-in scheduled task with normal rights and a priority above normal. Highest is a sign-in scheduled task with the highest run level and priority class High.

## Why

The owner asked for a choice of startup priority and reviewed this mapping. Only an elevated hook can remap CapsLock inside elevated windows.

## Consequences

Choosing a level removes the other mechanisms first, and a cancelled permission prompt keeps the old choice.
