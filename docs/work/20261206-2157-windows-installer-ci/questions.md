---
work_item: 20261206-2157-windows-installer-ci
created: 2026-12-06T21:58:23+07:00
---

# Questions: 20261206-2157-windows-installer-ci

| Decision | Work | Status |
|---|---|---|
| The installer is per-user: it installs under the user's program folder, needs no administrator rights, adds a Start menu shortcut and offers to start the program at the end | 20261206-2157-windows-installer-ci | reviewed |
| The uninstaller does not delete a scheduled task made by the High or Highest levels, because that needs administrator rights; the README tells users to choose Off first | 20261206-2157-windows-installer-ci | reviewed |

Commits: 62264da 13abf98 836cc9f 72c7df7
