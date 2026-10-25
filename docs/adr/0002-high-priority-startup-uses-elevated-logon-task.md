# High priority startup uses an elevated logon task

High priority startup must start CapsLang before other startup apps, and the remap must work without waiting for Explorer. An elevated `LogonTrigger` task for the current user (`NakornCode\CapsLang Startup`) starts CapsLang at sign-in with no UAC prompt and no Handoff. The process installs the keyboard hook straight away, then waits for the taskbar (`Shell_TrayWnd`) before it builds the tray. The Run key stays the default, because it is the path that works without a task.

This extends [ADR 0001](0001-run-key-starts-task-is-handoff-only.md): the handoff task stays Handoff-only, and the logon task is a separate task that only exists while High priority startup is on. Turning it off removes the logon task and falls back to the Run key.
