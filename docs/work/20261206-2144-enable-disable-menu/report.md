---
work_item: 20261206-2144-enable-disable-menu
created: 2026-12-06T21:46:52+07:00
---

# Report: Enable or disable CapsLang from the tray menu

## Result

The tray menu now has an Enabled entry above Exit. Unchecking it makes CapsLock behave normally again without closing the program, and the choice is remembered the next time CapsLang starts. Modifier keys and startup options are not done yet.

## Try it

1. Build and start the program as in the report of the first work item.
2. Right-click the tray icon and see Enabled with a check mark.
3. Choose Enabled to clear the check mark; CapsLock now toggles capital letters.
4. Exit and start the program again; it starts disabled.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| Menu shows Enabled with a check mark, choosing it toggles the check mark | person | Read: `show_menu` adds MF_CHECKED from `keyboard::is_enabled()` and `WM_COMMAND` flips it; a person must open the tray menu and toggle it. |
| While disabled, CapsLock toggles capital letters as normal | person | Read: the hook skips all handling when the flag is false; a person must press CapsLock while disabled. |
| After choosing Disabled and restarting, it starts disabled; no saved value starts enabled | person | Read: `main` calls `settings::get("Enabled", 1)` and the toggle calls `settings::set`; a person must restart the program after disabling it. |
| `cargo test` passes, including a settings round trip and a missing-name default | ran | evidence/task-01.md |
| `cargo build --release` succeeds and the exe is under 300 KB | ran | evidence/task-01.md |

## Unsure choices

None.

## Undo

Revert the feature commit of this work item, or delete the branch before it is merged.

## Needs you

The rows marked person above need one hand run on Windows. No other command is needed.

## Lessons

The settings test writes a real value into the registry and leaves it there. Add a delete call if more settings tests come.
