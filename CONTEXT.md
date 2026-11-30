# CapsLang

CapsLang remaps CapsLock to the next Windows input language, with real Caps Lock on Alt+CapsLock. It is a single elevated tray process.

## Language

**CapsLang**:
The single elevated process that owns the tray, the CapsLock remap, and Launch on startup.
_Avoid_: helper, service, stub, unelevated app

**Launch on startup**:
CapsLang becoming present — tray visible and remap active — when the user session is available after Restart, sign-in, or Shutdown+power-on.
_Avoid_: boot, autostart, logon (as the user-facing name)

**Handoff**:
An unelevated CapsLang transferring control to the elevated CapsLang, then exiting. Success means the elevated instance is actually running, not that a scheduler command returned success.
_Avoid_: relaunch, Run as administrator (for this step)

**Elevation**:
Running CapsLang as administrator so the remap still works when an elevated window is focused.
_Avoid_: admin mode (as a product mode)

**High priority startup**:
An option under Launch on startup that starts CapsLang at sign-in from an elevated logon task instead of the Run key: elevated, no UAC prompt, and independent of Explorer. Windows does not guarantee it a position among user processes. It turns Launch on startup on.
_Avoid_: Realtime, faster startup as the menu name (the startup timing is this option), first app (Windows decides the order)

**Process priority**:
Windows High process priority for the running CapsLang process, set once it is up.
_Avoid_: High priority (for this), Realtime

**Single instance**:
At most one CapsLang process. A second start is a Handoff or a quiet exit, not a second remap.
_Avoid_: mutex

**Diagnostic log**:
The always-on append-only file next to settings that records Launch on startup, Handoff, and hook installation (`result`, `error`).
_Avoid_: Event Log, debug output, trace
