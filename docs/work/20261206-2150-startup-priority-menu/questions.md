---
work_item: 20261206-2150-startup-priority-menu
created: 2026-12-06T21:55:23+07:00
---

# Questions: 20261206-2150-startup-priority-menu

| Decision | Work | Status |
|---|---|---|
| Low starts the program from the current user's Run key, which Windows reads after the desktop appears; it needs no extra rights and runs at normal priority | 20261206-2150-startup-priority-menu | reviewed |
| High creates a scheduled task that starts at sign-in with the user's normal rights and a task priority above normal | 20261206-2150-startup-priority-menu | reviewed |
| Highest creates a scheduled task that starts at sign-in with the highest run level and the task priority class High | 20261206-2150-startup-priority-menu | reviewed |

Commits: 7affed0 0ab42ba 79bfc1d 153cd85 29c82e2 782682f
