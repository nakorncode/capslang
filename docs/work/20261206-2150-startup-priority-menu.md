---
status: done
created: 2026-12-06T21:50:13+07:00
---

# Start with Windows at a chosen priority from the tray menu

## Problem

The user wants CapsLang to start by itself when they sign in to Windows, and to choose how early and how strongly it starts: low, high or highest. Today they must start it by hand every time.

## Decisions

| # | Decision | Why |
|---|---|---|
| D1 | The tray menu gets a submenu "Start with Windows" with four radio choices: Off, Low, High and Highest | The user asked for auto startup with low, high or highest priority. Source: the user's words, 2026-12-06 |
| D2 | Low starts the program from the current user's Run key, which Windows reads after the desktop appears; it needs no extra rights and runs at normal priority | The lightest mechanism; no prompt. Source: reviewed by the user, 2026-12-06 |
| D3 | High creates a scheduled task that starts at sign-in with the user's normal rights and a task priority above normal | Starts earlier than the Run key and before other logon programs. Source: reviewed by the user, 2026-12-06 |
| D4 | Highest creates a scheduled task that starts at sign-in with the highest run level and the task priority class High | Only an elevated hook can remap CapsLock inside elevated windows. Source: reviewed by the user, 2026-12-06 |
| D5 | The scheduled task is created from an XML file in the temp folder so it has no run-time limit, no battery stop and a single instance; creating or deleting a task needs rights, so the program runs the Windows task tool through a one-time elevation prompt and waits for its exit code | A task made by command line options alone stops after 72 hours and would silently kill the program |
| D6 | Choosing a level first removes the other mechanisms, so at most one startup entry exists; a cancelled prompt leaves the previous choice and the check mark unchanged | Avoids a double start and a lying menu |
| D7 | The chosen level is saved as a number value with the settings module (0 Off, 1 Low, 2 High, 3 Highest); the submenu check mark comes from it | Same storage as the other settings |
| D8 | The pure builders for the task XML and the task tool arguments are covered by unit tests; the registry and the prompt are checked by hand | Only the builders can be tested without changing the machine |

Withdrawn: a Windows service manager service; the startup folder shortcut; setting the process class from inside the program.

## Done when

- [ ] The menu shows a "Start with Windows" submenu with Off, Low, High and Highest, one marked, matching the saved level.
- [ ] Low writes a value named CapsLang under the current user's Run key holding the quoted path of the running executable; Off removes it.
- [ ] High and Highest create a scheduled task named CapsLang with a sign-in trigger; the task XML has the right run level and priority, no execution time limit and no battery stop (checked by test); creating it asks for one elevation prompt.
- [ ] Switching between levels leaves exactly one startup entry; cancelling the prompt keeps the old choice (checked by hand).
- [ ] After signing out and in, the program is running at each level (checked by hand).
- [x] `cargo test` passes including the builder tests, and `cargo build --release` stays under 300 KB.

## Result

The tray menu now has a "Start with Windows" submenu with Off, Low, High and Highest. Low starts CapsLang from the Run key after you sign in. High and Highest create a scheduled task that starts at sign-in, with the highest one running elevated so it also works in administrator windows. Creating or removing a task shows one Windows permission prompt. Nothing here has been run on a real machine yet; it is only built and unit-tested.

- person: Menu shows the Start with Windows submenu, one level marked
- person: Low writes the Run value, Off removes it
- person: High and Highest create the task; XML has run level, priority, no limit, no battery stop
- person: Switching leaves one entry; cancel keeps the old choice
- person: After sign-out and in, the program runs at each level
- ran: `cargo test` passes, release build under 300 KB

Left for the owner when the work closed:

The rows marked person above need a hand run on Windows with a sign-out and sign-in at each level. Also confirm that the scheduled task is created: the review could not run the elevated path, so how the task tool handles the protected temp file is unproven.

Commits: 0ab42ba, 79bfc1d, 153cd85.
