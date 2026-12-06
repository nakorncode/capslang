---
work_item: 20261206-2150-startup-priority-menu
created: 2026-12-06T21:55:18+07:00
---

# Report: Start with Windows at a chosen priority from the tray menu

## Result

The tray menu now has a "Start with Windows" submenu with Off, Low, High and Highest. Low starts CapsLang from the Run key after you sign in. High and Highest create a scheduled task that starts at sign-in, with the highest one running elevated so it also works in administrator windows. Creating or removing a task shows one Windows permission prompt. Nothing here has been run on a real machine yet; it is only built and unit-tested.

## Try it

1. Build and start the program.
2. Right-click the tray icon, open Start with Windows and choose Low.
3. Sign out and in; CapsLang starts by itself.
4. Choose High or Highest, accept the permission prompt, sign out and in again, and check it starts.
5. Choose Off to remove the startup entry (a prompt appears if a task must be removed).

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| Menu shows the Start with Windows submenu, one level marked | person | Read: `show_menu` builds it from the saved `Startup` value; a person must open the tray menu |
| Low writes the Run value, Off removes it | person | Read: `set_run_key` and `clear_run_key` are correct; a person must inspect the Run key |
| High and Highest create the task; XML has run level, priority, no limit, no battery stop | person | XML content is proven by tests (task 01); the single elevation prompt needs a person |
| Switching leaves one entry; cancel keeps the old choice | person | By hand; code reads correctly (level saved only when `apply` is true) |
| After sign-out and in, the program runs at each level | person | Sign out and in at each level |
| `cargo test` passes, release build under 300 KB | ran | evidence/full-check.txt |

## Unsure choices

- D2, D3 and D4: the meaning of Low, High and Highest. Low is the Run key, High is a sign-in task with normal rights and an above-normal priority, and Highest is an elevated sign-in task with a high priority. If wrong, only the mapping in the startup module changes.

## Undo

Revert the three feature or fix commits of this work item, newest first, or delete the branch before it is merged. Startup entries already created on a machine are removed by choosing Off.

## Needs you

The rows marked person above need a hand run on Windows with a sign-out and sign-in at each level. Also confirm that the scheduled task is created: the review could not run the elevated path, so how the task tool handles the protected temp file is unproven.

## Lessons

The elevated path cannot be tested by a program, so the review read the code only. Add a safe way to test elevation, such as a dry-run flag, if this area grows.
