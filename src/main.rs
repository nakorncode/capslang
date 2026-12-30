#![windows_subsystem = "windows"]

mod indicator;
mod keyboard;
mod overlay;
mod render;
mod settings;
mod startup;
mod target;
mod tray;
mod uia;

use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows_sys::Win32::System::Threading::CreateMutexW;

fn main() {
    let name: Vec<u16> = "Local\\CapsLang".encode_utf16().chain(std::iter::once(0)).collect();
    let _mutex = unsafe { CreateMutexW(null_mut(), 0, name.as_ptr()) };
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        return;
    }
    keyboard::set_enabled(settings::get("Enabled", 1) != 0);
    let mask = [("ShiftCapsLock", 1), ("CtrlCapsLock", 2), ("AltCapsLock", 4)]
        .iter()
        .filter(|(name, _)| settings::get(name, 1) != 0)
        .fold(0, |acc, &(_, bit)| acc | bit);
    keyboard::set_modifier_mask(mask);
    if !keyboard::install() {
        return;
    }
    indicator::set_enabled(settings::get("Indicator", 0) != 0);
    indicator::set_click(settings::get("IndicatorClick", 1) != 0);
    indicator::start();
    std::process::exit(tray::run());
}
