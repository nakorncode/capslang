# Run key starts CapsLang; the scheduled task is Handoff-only

Launch on startup must show the tray after Restart, sign-in, and Shutdown+power-on. An `ONLOGON` task with highest privileges often does not fire on Fast Startup, and can start before the tray can exist. CapsLang therefore starts from the current-user Run key (after Explorer), and keeps an on-demand elevated task only so Handoff can `/Run` without a UAC prompt.
