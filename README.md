# CapsLang

CapsLang is a tiny Windows tray program that turns the CapsLock key into a "change input language" key. It runs in the background, uses almost no memory, and does nothing else.

## Download

Get the Windows installer from the [latest release](https://github.com/nakorncode/capslang/releases/latest) and run it. After the installer finishes, start CapsLang from the Start menu. An icon appears in the notification area.

## Using it

Press CapsLock in any window to switch to the next input language. Capital letters are not toggled while CapsLang is enabled.

To get the normal Caps Lock behavior for a moment, hold a key while pressing CapsLock. The keys that count are the ones checked under **Use real Caps Lock with** in the tray menu: **Shift + CapsLock**, **Ctrl + CapsLock** and **Alt + CapsLock**.

Only one copy runs at a time. To quit, right-click the tray icon and choose **Exit**.

## Tray menu

Right-click the tray icon to see the settings. Every choice is saved for the current Windows user and remembered the next time CapsLang starts.

| Entry | What it does | Default |
|---|---|---|
| **Enabled** | Turns the CapsLock remap on or off. When off, CapsLock works as usual. | On |
| **Use real Caps Lock with** | A submenu with **Shift + CapsLock**, **Ctrl + CapsLock** and **Alt + CapsLock**. Each one that is checked makes that key held together with CapsLock give the normal Caps Lock (it toggles capital letters) instead of changing the language. Any number can be checked. | All checked |
| **Start with Windows** | Starts CapsLang when you sign in. Choose one level (see below). | Off |

### Start with Windows

| Level | How it starts |
|---|---|
| **Off** | CapsLang does not start by itself. |
| **Low** | Started from your user Run list after you sign in, with normal rights and priority. No prompt. |
| **High** | A scheduled task starts it at sign-in with normal rights and above-normal priority. |
| **Highest** | A scheduled task starts it at sign-in with the highest run level and high priority. Choose this one if CapsLock must also work inside windows that run as administrator. |

Choosing High or Highest, or switching away from them, shows one Windows permission prompt, because creating or removing a scheduled task needs administrator rights. If you cancel the prompt, your previous choice stays. Only one startup entry exists at a time.

Before uninstalling, choose **Off** if you used High or Highest. The uninstaller runs without administrator rights, so it cannot remove the scheduled task itself.

## Build from source

You need a Rust toolchain for Windows.

```
cargo build --release
```

The program is `target\release\CapsLang.exe`. Run `cargo test` to run the tests.

## License

CapsLang is released under the [MIT License](LICENSE).
