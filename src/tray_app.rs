use crate::diag;
use crate::help_text;
use crate::hook;
use crate::settings::Settings;
use crate::startup::{ensure_registered, is_high_priority_startup_enabled, is_startup_enabled};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};
use windows::core::PCWSTR;
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, FindWindowW, GetMessageW, MessageBoxW, PeekMessageW, TranslateMessage,
    MB_ICONINFORMATION, MB_OK, MSG, PM_REMOVE, WM_QUIT,
};

const ID_VERSION: &str = "version";
const ID_ENABLED: &str = "enabled";
const ID_STARTUP: &str = "startup";
const ID_HIGH_PRIORITY_STARTUP: &str = "high-priority-startup";
const ID_HELP: &str = "help";
const ID_EXIT: &str = "exit";
const TRAY_RETRY: Duration = Duration::from_secs(15);
const TRAY_RETRY_GAP: Duration = Duration::from_millis(500);
const SHELL_WAIT: Duration = Duration::from_secs(90);
const SHELL_POLL: Duration = Duration::from_millis(50);

pub fn run_tray(
    enabled_on: bool,
    startup_on: bool,
    high_priority_on: bool,
    startup_mode: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    if startup_mode {
        // main() already installed the hook, so CapsLock works while Windows is still starting.
        wait_for_shell();
    }

    let deadline = Instant::now() + TRAY_RETRY;
    let (tray_ui, enabled_item, startup_item, high_priority_item) = loop {
        // Services the installed hook during the retry gap, before the message loop exists.
        pump_pending_messages();
        match try_build_tray(enabled_on, startup_on, high_priority_on) {
            Ok(built) => break built,
            Err(error) if Instant::now() >= deadline => return Err(error),
            Err(_) => thread::sleep(TRAY_RETRY_GAP),
        }
    };
    diag::write("tray", &[("result", "ok")]);
    let _tray = tray_ui;

    hook::force_caps_lock_off();

    let running = AtomicBool::new(true);
    let menu_channel = MenuEvent::receiver();

    unsafe {
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).into() {
            while let Ok(event) = menu_channel.try_recv() {
                match event.id.as_ref() {
                    ID_ENABLED => {
                        let checked = enabled_item.is_checked();
                        hook::set_enabled(checked);
                        let mut settings = Settings::load();
                        settings.enabled = checked;
                        let _ = settings.save();
                    }
                    ID_STARTUP => {
                        let launch = startup_item.is_checked();
                        let high = launch && high_priority_item.is_checked();
                        apply_startup(launch, high, &startup_item, &high_priority_item);
                    }
                    ID_HIGH_PRIORITY_STARTUP => {
                        let high = high_priority_item.is_checked();
                        let launch = high || startup_item.is_checked();
                        apply_startup(launch, high, &startup_item, &high_priority_item);
                    }
                    ID_HELP => show_help(),
                    ID_EXIT => {
                        diag::write("exit", &[("reason", "menu")]);
                        running.store(false, Ordering::Relaxed);
                        windows::Win32::UI::WindowsAndMessaging::PostQuitMessage(0);
                    }
                    _ => {}
                }
            }

            if message.message == WM_QUIT {
                break;
            }

            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);

            if !running.load(Ordering::Relaxed) {
                break;
            }
        }
    }

    Ok(())
}

fn apply_startup(
    launch_on_startup: bool,
    high_priority: bool,
    startup_item: &CheckMenuItem,
    high_priority_item: &CheckMenuItem,
) {
    let result = ensure_registered(launch_on_startup, high_priority);
    match result {
        Ok(()) => diag::write(
            "register",
            &[
                ("startup", if launch_on_startup { "1" } else { "0" }),
                ("high", if high_priority { "1" } else { "0" }),
                ("result", "ok"),
            ],
        ),
        Err(error) => diag::write(
            "register",
            &[
                ("startup", if launch_on_startup { "1" } else { "0" }),
                ("high", if high_priority { "1" } else { "0" }),
                ("result", "err"),
                ("error", &error),
            ],
        ),
    }

    // Show what Windows actually has, so a failed step does not leave a checkmark that lies.
    startup_item.set_checked(is_startup_enabled());
    high_priority_item.set_checked(is_high_priority_startup_enabled());
}

fn try_build_tray(
    enabled_on: bool,
    startup_on: bool,
    high_priority_on: bool,
) -> Result<(TrayIcon, CheckMenuItem, CheckMenuItem, CheckMenuItem), Box<dyn std::error::Error>> {
    let icon = load_icon()?;
    let version_label = format!("CapsLang {}", env!("CARGO_PKG_VERSION"));
    let version_item = MenuItem::with_id(ID_VERSION, &version_label, false, None);
    let enabled_item = CheckMenuItem::with_id(ID_ENABLED, "Enabled", true, enabled_on, None);
    let startup_item =
        CheckMenuItem::with_id(ID_STARTUP, "Launch on startup", true, startup_on, None);
    let high_priority_item = CheckMenuItem::with_id(
        ID_HIGH_PRIORITY_STARTUP,
        "High priority startup",
        true,
        high_priority_on,
        None,
    );
    let help_item = MenuItem::with_id(ID_HELP, "Help", true, None);
    let exit_item = MenuItem::with_id(ID_EXIT, "Exit", true, None);

    let menu = Menu::new();
    menu.append(&version_item)?;
    menu.append(&PredefinedMenuItem::separator())?;
    menu.append(&enabled_item)?;
    menu.append(&startup_item)?;
    menu.append(&high_priority_item)?;
    menu.append(&PredefinedMenuItem::separator())?;
    menu.append(&help_item)?;
    menu.append(&PredefinedMenuItem::separator())?;
    menu.append(&exit_item)?;

    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("CapsLang: CapsLock switches input language")
        .with_icon(icon)
        .build()?;

    Ok((tray, enabled_item, startup_item, high_priority_item))
}

fn wait_for_shell() {
    let started = Instant::now();
    let deadline = started + SHELL_WAIT;
    let ready = loop {
        pump_pending_messages();
        if shell_ready() {
            break true;
        }
        if Instant::now() >= deadline {
            break false;
        }
        thread::sleep(SHELL_POLL);
    };
    diag::write(
        "shell",
        &[
            ("ready", if ready { "1" } else { "0" }),
            ("waited_ms", &started.elapsed().as_millis().to_string()),
        ],
    );
}

fn shell_ready() -> bool {
    let class = wide("Shell_TrayWnd");
    unsafe {
        FindWindowW(PCWSTR(class.as_ptr()), PCWSTR::null()).is_ok_and(|hwnd| !hwnd.is_invalid())
    }
}

/// Keeps the low-level keyboard hook alive while the tray does not exist yet.
fn pump_pending_messages() {
    unsafe {
        let mut message = MSG::default();
        while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

fn load_icon() -> Result<Icon, Box<dyn std::error::Error>> {
    let bytes = include_bytes!("../assets/tray-icon.png");
    let image = image::load_from_memory(bytes)?.into_rgba8();
    let (width, height) = image.dimensions();
    Icon::from_rgba(image.into_raw(), width, height).map_err(|e| e.into())
}

fn show_help() {
    let title = wide("CapsLang Help");
    let body = wide(help_text());
    unsafe {
        let _ = MessageBoxW(
            None,
            PCWSTR(body.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}
