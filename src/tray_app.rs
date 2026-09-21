use crate::diag;
use crate::help_text;
use crate::hook;
use crate::settings::Settings;
use crate::startup::ensure_registered;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};
use windows::core::PCWSTR;
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, MessageBoxW, TranslateMessage, MB_ICONINFORMATION, MB_OK, MSG,
    WM_QUIT,
};

const ID_VERSION: &str = "version";
const ID_ENABLED: &str = "enabled";
const ID_STARTUP: &str = "startup";
const ID_HELP: &str = "help";
const ID_EXIT: &str = "exit";
const TRAY_RETRY: Duration = Duration::from_secs(15);
const TRAY_RETRY_GAP: Duration = Duration::from_millis(500);

pub fn run_tray(enabled_on: bool, startup_on: bool) -> Result<(), Box<dyn std::error::Error>> {
    let deadline = Instant::now() + TRAY_RETRY;
    let (tray_ui, enabled_item, startup_item) = loop {
        match try_build_tray(enabled_on, startup_on) {
            Ok(built) => break built,
            Err(error) if Instant::now() >= deadline => return Err(error),
            Err(_) => thread::sleep(TRAY_RETRY_GAP),
        }
    };
    diag::write("tray", &[("result", "ok")]);
    let _tray = tray_ui;

    hook::install(enabled_on);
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
                        let checked = startup_item.is_checked();
                        match ensure_registered(checked) {
                            Ok(()) => diag::write(
                                "register",
                                &[
                                    ("startup", if checked { "1" } else { "0" }),
                                    ("result", "ok"),
                                ],
                            ),
                            Err(error) => diag::write(
                                "register",
                                &[
                                    ("startup", if checked { "1" } else { "0" }),
                                    ("result", "err"),
                                    ("error", &error),
                                ],
                            ),
                        }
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

fn try_build_tray(
    enabled_on: bool,
    startup_on: bool,
) -> Result<(TrayIcon, CheckMenuItem, CheckMenuItem), Box<dyn std::error::Error>> {
    let icon = load_icon()?;
    let version_label = format!("CapsLang {}", env!("CARGO_PKG_VERSION"));
    let version_item = MenuItem::with_id(ID_VERSION, &version_label, false, None);
    let enabled_item = CheckMenuItem::with_id(ID_ENABLED, "Enabled", true, enabled_on, None);
    let startup_item =
        CheckMenuItem::with_id(ID_STARTUP, "Launch on startup", true, startup_on, None);
    let help_item = MenuItem::with_id(ID_HELP, "Help", true, None);
    let exit_item = MenuItem::with_id(ID_EXIT, "Exit", true, None);

    let menu = Menu::new();
    menu.append(&version_item)?;
    menu.append(&PredefinedMenuItem::separator())?;
    menu.append(&enabled_item)?;
    menu.append(&startup_item)?;
    menu.append(&PredefinedMenuItem::separator())?;
    menu.append(&help_item)?;
    menu.append(&PredefinedMenuItem::separator())?;
    menu.append(&exit_item)?;

    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("CapsLang: CapsLock switches input language")
        .with_icon(icon)
        .build()?;

    Ok((tray, enabled_item, startup_item))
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
