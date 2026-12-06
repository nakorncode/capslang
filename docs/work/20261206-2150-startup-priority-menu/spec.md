---
id: 20261206-2150-startup-priority-menu
status: active
created: 2026-12-06T21:50:13+07:00
kind: feature
---

# Start with Windows at a chosen priority from the tray menu

## Problem

The user wants CapsLang to start by itself when they sign in to Windows, and to choose how early and how strongly it starts: low, high or highest. Today they must start it by hand every time.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | The tray menu gets a submenu "Start with Windows" with four radio choices: Off, Low, High and Highest | The user asked for auto startup with low, high or highest priority | the user's words, 2026-12-06 |
| D2 | Low starts the program from the current user's Run key, which Windows reads after the desktop appears; it needs no extra rights and runs at normal priority | The lightest mechanism; no prompt | proposed by assistant: the user's word "low" has no fixed meaning, so this mapping is a judgement; if wrong, the mapping changes in one module |
| D3 | High creates a scheduled task that starts at sign-in with the user's normal rights and a task priority above normal | Starts earlier than the Run key and before other logon programs | proposed by assistant: same reason as D2 |
| D4 | Highest creates a scheduled task that starts at sign-in with the highest run level and the task priority class High | Only an elevated hook can remap CapsLock inside elevated windows | proposed by assistant: same reason as D2 |
| D5 | The scheduled task is created from an XML file in the temp folder so it has no run-time limit, no battery stop and a single instance; creating or deleting a task needs rights, so the program runs the Windows task tool through a one-time elevation prompt and waits for its exit code | A task made by command line options alone stops after 72 hours and would silently kill the program | assistant |
| D6 | Choosing a level first removes the other mechanisms, so at most one startup entry exists; a cancelled prompt leaves the previous choice and the check mark unchanged | Avoids a double start and a lying menu | assistant |
| D7 | The chosen level is saved as a number value with the settings module (0 Off, 1 Low, 2 High, 3 Highest); the submenu check mark comes from it | Same storage as the other settings | assistant |
| D8 | The pure builders for the task XML and the task tool arguments are covered by unit tests; the registry and the prompt are checked by hand | Only the builders can be tested without changing the machine | assistant |

Withdrawn: a Windows service manager service; the startup folder shortcut; setting the process class from inside the program.

## Acceptance

- [ ] The menu shows a "Start with Windows" submenu with Off, Low, High and Highest, one marked, matching the saved level.
- [ ] Low writes a value named CapsLang under the current user's Run key holding the quoted path of the running executable; Off removes it.
- [ ] High and Highest create a scheduled task named CapsLang with a sign-in trigger; the task XML has the right run level and priority, no execution time limit and no battery stop (checked by test); creating it asks for one elevation prompt.
- [ ] Switching between levels leaves exactly one startup entry; cancelling the prompt keeps the old choice (checked by hand).
- [ ] After signing out and in, the program is running at each level (checked by hand).
- [ ] `cargo test` passes including the builder tests, and `cargo build --release` stays under 300 KB.

## Out of scope

- An installer, the README, a custom icon.

## Technical shape

A startup module holds the pure builders (task XML for a level and executable path, the task tool argument strings), the Run key read, write and delete, and the function that applies a level: remove the other entries, create the new one, return success or failure. The tray module adds the submenu, calls apply, and saves the level only when apply succeeds. The elevation uses the shell run-as verb on the task tool and waits for its exit code.

## Risks and unverified facts

- The behaviour of the prompt, the task at sign-in and priority classes cannot be run by an automated test; the owner confirms them by hand.
- Removing a task created elevated needs the prompt too.

## Provenance

- Roadmap row R4 and the user's direction of 2026-12-06.
