---
id: 20261230-1703-caret-language-indicator
created: 2026-12-30T17:03:00+07:00
work_item: none
status: current
superseded_by: none
---

# Can Windows show a macOS-style input language indicator at the text caret?

## Question

Can Windows show the current input language next to the text caret, as macOS does, does a tool or mod
already do it, can CapsLang do it, and what limits it? Idea I1 waits on this.

## Answer

Yes, on a best-effort basis. No native caret indicator was found. Existing options include the Windhawk
mod Language Cursor (source read) and several AutoHotkey tools. CapsLang can do it itself with a click-through
overlay window: find the caret with `GetGUIThreadInfo`, then the MSAA caret object, and show nothing when
neither reports one. Some apps report no caret. Showing the badge only when a caret is found, briefly after
a CapsLock switch, and not while the foreground window covers its monitor, should keep it out of most games,
but none of this has been tried in a game or a real app.

## Findings

| Finding | State | Source |
|---|---|---|
| No native caret indicator in Windows 10/11; only the taskbar language indicator | unverified | Web search found none; a check of the Windows 11 typing and accessibility settings would settle it |
| PowerToys has no such feature; issues 27293 and 27789 request it | verified | https://github.com/microsoft/PowerToys/issues/27293, https://github.com/microsoft/PowerToys/issues/27789 |
| Windhawk mod Language Cursor 1.1.0 follows the mouse pointer and can move to the text caret while typing; it can show only briefly after a switch, hides in full-screen apps, runs in its own process and installs no hooks | verified | https://github.com/ramensoftware/windhawk-mods/blob/main/mods/language-cursor.wh.cpp (read 2026-12-30, not run) |
| The mod finds the caret with `GetGUIThreadInfo`, then `AccessibleObjectFromWindow(OBJID_CARET)`, and uses neither UI Automation | verified | Same source, `CaretRect` |
| The mod reads the layout from the focused thread and handles `ApplicationFrameWindow` through its `CoreWindow` child | verified | Same source, `ForegroundLayout` |
| The mod calls a window full screen when its rectangle covers the whole monitor | verified | Same source, `IsFullscreen` |
| Other open-source tools: Xpom/language-indicator (says it hides in full-screen games), MAXZVER/caret-lang-indicator (adds a UI Automation fallback), yakunins/language-indicator, abgox/InputTip (AGPL-3.0); all MIT except InputTip | verified | Project READMEs at github.com; none was run |
| Keyboard Layout Indicator (al-soft.com) is a commercial tool with a caret indicator and per-app exclusions | verified | https://al-soft.com/keyboard-layout-indicator/ |
| `GetGUIThreadInfo` returns the system caret of another thread; apps that draw their own caret are not covered by it | verified | https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getguithreadinfo |
| Which apps report a caret (Chrome, Edge, Electron, VS Code, Windows Terminal, WinUI, Java) | unverified | A probe program run against each app would settle it |
| Asking a Chromium app for accessibility objects can switch its accessibility mode on, which costs performance | unverified | https://chromium.googlesource.com/chromium/src/+/lkgr/docs/accessibility/overview.md describes detection; measuring the OBJID_CARET query would settle it |
| Console windows report a wrong layout from `GetKeyboardLayout` | unverified | Community reports; a probe in conhost and Windows Terminal would settle it |
| `windows-sys` 0.101.0 binds `AccessibleObjectFromWindow` and `SHQueryUserNotificationState` but no `IAccessible` interface, so its method table must be declared by hand | verified | Search of the crate source in the local Cargo registry |
| `SHQueryUserNotificationState` reports `QUNS_BUSY`, `QUNS_RUNNING_D3D_FULL_SCREEN` and `QUNS_PRESENTATION_MODE` | verified | https://learn.microsoft.com/en-us/windows/win32/api/shellapi/ne-shellapi-query_user_notification_state |
| A borderless full-screen game is caught by the monitor rectangle check; a windowed game is not | unverified | Follows from the check; a run with games would settle it |
| A low-level keyboard hook must return within `LowLevelHooksTimeout` (at most 1000 ms), so caret queries must run outside the hook | verified | https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc |
| A non-elevated CapsLang cannot read the caret of an elevated window, and the overlay cannot show over exclusive full screen | unverified | A run against an elevated window and a D3D exclusive game would settle it |
| Anti-cheat software may react to an overlay or a keyboard hook | unverified | No policy found; the game publisher's rules would settle it |

## Sketch for CapsLang

Not a plan. It keeps the minimal-program decision
(`docs/decisions/20261206-2139-minimal-rust-tray-program.md`).

- After a CapsLock switch, post a message and return from the hook. A worker waits for the new layout,
  because `WM_INPUTLANGCHANGEREQUEST` is posted and takes effect later.
- Show a layered, click-through, no-activate, topmost tool window for about a second at the caret.
- Show nothing when there is no caret, when the foreground window covers its monitor, or when
  `SHQueryUserNotificationState` reports full screen or presentation. A clipped or hidden mouse pointer
  (`GetClipCursor`, `GetCursorInfo`) is a possible extra signal, but Windows also hides the pointer while typing.
- Add a tray menu entry to turn the indicator on and off.
- A switch made with Win+Space shows nothing unless the program also watches for layout changes.
- The 300 KB limit looks reachable with GDI drawing; not measured.

## Sources

- https://github.com/ramensoftware/windhawk-mods/blob/main/mods/language-cursor.wh.cpp
- https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getguithreadinfo
- https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc
- https://learn.microsoft.com/en-us/windows/win32/api/shellapi/ne-shellapi-query_user_notification_state
- https://github.com/Xpom/language-indicator
- https://github.com/MAXZVER/caret-lang-indicator
- https://github.com/yakunins/language-indicator
- https://github.com/abgox/InputTip
- https://github.com/microsoft/PowerToys/issues/27293
