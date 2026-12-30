# CapsLang

CapsLang is a small Windows program that changes the input language when you press the CapsLock key. It runs in the background, shows an icon in the notification area, can show which language you switched to, and does nothing else.

## Download

Download the Windows installer from the [latest release](https://github.com/nakorncode/capslang/releases/latest) and run it. When the installation finishes, start CapsLang from the Start menu. Its icon then appears in the notification area.

## How to use

Press CapsLock in any window to change to the next input language. While CapsLang is enabled, CapsLock no longer turns capital letters on or off.

To use the normal Caps Lock function, hold Shift, Ctrl or Alt while you press CapsLock. Which of these keys take effect is set in the tray menu under **Use normal Caps Lock when holding**.

Only one copy of CapsLang runs at a time. To close it, right-click its icon and choose **Exit**.

## Tray menu

Right-click the CapsLang icon to open the menu. CapsLang saves every setting for your Windows user account and applies it the next time the program starts.

| Menu item | Purpose | Default |
|---|---|---|
| **Enable CapsLang** | Turns the language change on or off. While it is off, CapsLock works as it normally does. | On |
| **Show language indicator** | Turns the small language pill on or off. See [Language indicator](#language-indicator). | Off |
| **Show on click** | Shows the language pill when you left-click, so you can see the current language. It is greyed out while **Show language indicator** is off. See [Language indicator](#language-indicator). | On |
| **Use normal Caps Lock when holding** | Opens a submenu with **Shift**, **Ctrl** and **Alt**. For each key that is checked, holding that key while you press CapsLock turns capital letters on or off instead of changing the language. You can check any number of keys. | All checked |
| **Start with Windows** | Starts CapsLang automatically when you sign in. Choose one of the options described below. | Off |

### Start with Windows

| Option | Behavior |
|---|---|
| **Off** | CapsLang does not start automatically. |
| **Low (after sign-in)** | Windows starts CapsLang from your list of startup programs after you sign in. It runs with your normal permissions and priority. No permission prompt appears. |
| **High (at sign-in)** | A scheduled task starts CapsLang as you sign in. It runs with your normal permissions and a higher priority. |
| **Highest (at sign-in, as administrator)** | A scheduled task starts CapsLang as you sign in, with administrator permissions and a high priority. Choose this option if CapsLock must also work in windows that run as administrator. |

Creating or removing a scheduled task requires administrator permission, so Windows asks you to confirm once when you choose **High** or **Highest**, or when you change from either of them to another option. If you decline, CapsLang keeps your previous choice. Only one startup method is active at a time.

Before you uninstall CapsLang, choose **Off** if you were using **High** or **Highest**. The uninstaller does not run as administrator, so it cannot remove the scheduled task.

## Language indicator

After you press CapsLock, or release Alt+Shift, a small pill appears next to the text cursor. It lists the installed languages as two-letter codes and highlights the one you are now typing in. The pill fades out after about one and a half seconds. It follows the light or dark theme of Windows apps. CapsLang does not change Alt+Shift itself: Windows still switches the language, and CapsLang only shows the pill.

When you left-click, the pill also appears with the current language, without the sliding highlight. This is turned off by unchecking **Show on click** in the tray menu. A click shortly after a key switch (within half a second) does not show the pill.

The pill is off by default; turn it on with **Show language indicator** in the tray menu. It appears only where the program can find the text cursor, so some apps with their own user interface toolkit, such as Zed and OpenCode desktop, show no pill. It stays hidden in full-screen and borderless windows, in presentation mode, and when the mouse pointer is confined to a window. To turn it off, uncheck **Show language indicator** in the tray menu.

## Build from source

You need the Rust toolchain for Windows. To build the program, run:

```
cargo build --release
```

The program is created at `target\release\CapsLang.exe`. To run the tests, use `cargo test`.

## License

CapsLang is released under the [MIT License](LICENSE).
