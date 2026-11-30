# CapsLang

![CapsLang](assets/capslang-icon.png)

Switch Windows input languages with **CapsLock**. Keep the real Caps Lock behind **Alt+CapsLock**. That is the whole product.

CapsLang is a tiny **Rust** tray binary. It stays out of the way and runs elevated so the remap still works when the focused window is an administrator app.

## Install

Grab the latest Windows build from
[Releases](https://github.com/nakorncode/capslang/releases/latest):

| File | Use |
| --- | --- |
| `CapsLang-Setup-win-x64.exe` | Installer |
| `CapsLang-Portable-win-x64.zip` | Unpack and run `CapsLang.exe` |
| `CapsLang-SHA256SUMS.txt` | Checksums |

No .NET runtime. No Tauri/WebView bundle — just the CapsLang executable.

## How it works

| Input | Result |
| --- | --- |
| `CapsLock` | Next Windows input language |
| `Alt+CapsLock` | Toggle real Caps Lock |

Language switching uses `WM_INPUTLANGCHANGEREQUEST` on the foreground window. CapsLang does **not** fake `Win+Space`.

### Elevation (one UAC, then quiet)

Windows blocks low-level keyboard hooks from a normal process when an elevated window is focused. CapsLang therefore runs as administrator.

1. First launch asks for UAC once.
2. CapsLang writes a current-user Run key so Explorer starts it after logon — including Shutdown+power-on (Fast Startup). High priority startup adds an elevated logon task (`NakornCode\CapsLang Startup`) that starts it at sign-in instead.
3. It also registers an on-demand elevated task (`NakornCode\CapsLang`). Later double-clicks use that task so Windows does not ask for UAC again.

High priority startup starts CapsLang elevated at sign-in, with no UAC prompt and without depending on Explorer's Run key. The Run-key path works differently: Explorer starts an unelevated CapsLang, which hands off to the elevated instance and exits. Windows does not guarantee CapsLang is the first process.

CapsLang runs at **High** process priority so the CapsLock remap stays responsive.

Defaults: remap **Enabled**, **Launch on startup**, and elevated task registration are all on.

### Tray menu

- **Enabled** — remap on/off
- **Launch on startup** — start CapsLang when the user session is available
- **High priority startup** — start CapsLang at sign-in from an elevated logon task instead of the Run key (turns Launch on startup on)
- **Help** — short overview
- **Exit** — quit

Settings file: `%LOCALAPPDATA%\CapsLang\settings.json`

### High priority startup

Launch on startup uses the Run key, which Explorer starts after the desktop loads. High priority startup adds an elevated task for your user, `NakornCode\CapsLang Startup`, that starts CapsLang at sign-in instead.

The task guarantees two things: CapsLang starts elevated with no UAC prompt, and the start does not depend on Explorer's Run key. It does not guarantee CapsLang is the first process — Windows decides when a logon task runs relative to the rest of the session.

Measured on the author's Windows 11 machine: CapsLang started #21 of 73 user-session processes, about 19 s after boot (from the boot time and the first log line), behind `explorer.exe`, `SearchHost` and `StartMenuExperienceHost`.

Once the elevated CapsLang is running, the keyboard hook is installed before startup registration, so the remap does not wait on registration; the measured gap from process start to the `register` log line was 0.14-3.59 s at logon. The tray appears once the taskbar exists. Turning it off removes that task and returns to the Run key.

To measure your own machine after a sign-in:

```bash
powershell -ExecutionPolicy Bypass -File scripts/check-startup-order.ps1
```

## Tips

- If PowerToys (or anything else) also remaps CapsLock, turn that remap off.
- Uninstall/disable startup from the tray, or remove the CapsLang Run key and the `NakornCode\CapsLang` and `NakornCode\CapsLang Startup` tasks in Task Scheduler.
- CapsLang is Windows-only.

## Build

Needs a Rust MSVC toolchain (`stable-x86_64-pc-windows-msvc`). Installer packaging also needs [Inno Setup 6](https://jrsoftware.org/isinfo.php).

```powershell
cargo build --release
.\target\release\CapsLang.exe
```

Ship assets locally:

```powershell
.\scripts\publish-release.ps1
```

Output lands in `artifacts\release\`.

## Release CI

```powershell
git tag v1.0.1
git push origin v1.0.1
```

GitHub Actions publishes the portable ZIP, Inno installer, and checksums.

## Credit

[nakorncode](https://github.com/nakorncode)

## License

MIT
