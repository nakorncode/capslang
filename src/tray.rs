use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicU32, Ordering};

use crate::{indicator, keyboard, settings, startup};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DispatchMessageW,
    GetCursorPos, GetMessageW, GetSystemMetrics, HICON, LoadIconW, LoadImageW, PostMessageW,
    PostQuitMessage, RegisterClassW, RegisterWindowMessageW, SetForegroundWindow, TrackPopupMenu,
    TranslateMessage, IDI_APPLICATION, IMAGE_ICON, LR_DEFAULTCOLOR, MF_CHECKED, MF_GRAYED, MF_POPUP,
    MF_SEPARATOR, MF_STRING, MSG, SM_CXSMICON, SM_CYSMICON, TPM_RIGHTBUTTON, WM_APP, WM_COMMAND,
    WM_CONTEXTMENU, WM_NULL, WM_RBUTTONUP, WNDCLASSW,
};

/// Callback message the notification-area icon sends to the hidden window.
const WM_TRAY: u32 = WM_APP + 1;
/// Menu command id of the Exit entry.
const EXIT_ID: u32 = 1;
/// Menu command id of the checkable Enabled entry.
const ENABLED_ID: u32 = 2;
/// Menu command id of the checkable Show language indicator entry.
const INDICATOR_ID: u32 = 10;
/// Menu command id of the checkable Show on click entry.
const CLICK_ID: u32 = 11;
/// Menu entries that choose which modifiers keep CapsLock: id, text, setting name, mask bit.
const MODIFIERS: [(u32, &str, &str, u32); 3] = [
    (3, "Shift", "ShiftCapsLock", 1),
    (4, "Ctrl", "CtrlCapsLock", 2),
    (5, "Alt", "AltCapsLock", 4),
];

/// Menu command ids of the Start with Windows entries, in level order: Off, Low, High, Highest.
const STARTUP_IDS: std::ops::Range<u32> = 6..10;
/// Text of the Start with Windows entries, in the same order as `STARTUP_IDS`.
const STARTUP_TEXT: [&str; 4] = ["Off", "Low (after sign-in)", "High (at sign-in)", "Highest (at sign-in, as administrator)"];

/// Message id that Explorer broadcasts when it recreates the taskbar.
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

/// Shows the tray icon and runs the message loop until Exit. Returns the exit code.
pub fn run() -> i32 {
    unsafe {
        let instance = GetModuleHandleW(null_mut());
        let class_name = wide("CapsLangTray");
        let mut class: WNDCLASSW = std::mem::zeroed();
        class.lpfnWndProc = Some(window_proc);
        class.hInstance = instance;
        class.lpszClassName = class_name.as_ptr();
        RegisterClassW(&class);
        TASKBAR_CREATED.store(
            RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),
            Ordering::Relaxed,
        );

        // A top-level window that is never shown: broadcasts do not reach message-only windows.
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            class_name.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        add_icon(hwnd);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        msg.wParam as i32
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let taskbar = TASKBAR_CREATED.load(Ordering::Relaxed);
    if msg == WM_TRAY && (lparam as u32 == WM_RBUTTONUP || lparam as u32 == WM_CONTEXTMENU) {
        show_menu(hwnd);
    } else if msg == WM_COMMAND && (wparam & 0xffff) as u32 == EXIT_ID {
        Shell_NotifyIconW(NIM_DELETE, &icon_data(hwnd));
        PostQuitMessage(0);
    } else if msg == WM_COMMAND && (wparam & 0xffff) as u32 == ENABLED_ID {
        let on = !keyboard::is_enabled();
        keyboard::set_enabled(on);
        settings::set("Enabled", on as u32);
    } else if msg == WM_COMMAND && (wparam & 0xffff) as u32 == INDICATOR_ID {
        let on = !indicator::is_enabled();
        indicator::set_enabled(on);
        settings::set("Indicator", on as u32);
    } else if msg == WM_COMMAND && (wparam & 0xffff) as u32 == CLICK_ID {
        let on = !indicator::click_enabled();
        indicator::set_click(on);
        settings::set("IndicatorClick", on as u32);
    } else if msg == WM_COMMAND && MODIFIERS.iter().any(|m| m.0 == (wparam & 0xffff) as u32) {
        toggle_modifier((wparam & 0xffff) as u32);
    } else if msg == WM_COMMAND && STARTUP_IDS.contains(&((wparam & 0xffff) as u32)) {
        choose_startup((wparam & 0xffff) as u32);
    } else if taskbar != 0 && msg == taskbar {
        add_icon(hwnd);
    } else {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    0
}

unsafe fn show_menu(hwnd: HWND) {
    let menu = CreatePopupMenu();
    // Disabled and read-only: it sends no WM_COMMAND and opens no dialog.
    let about = wide(&format!("About CapsLang {}", env!("CARGO_PKG_VERSION")));
    AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, about.as_ptr());
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    let check = if keyboard::is_enabled() { MF_CHECKED } else { 0 };
    AppendMenuW(menu, MF_STRING | check, ENABLED_ID as usize, wide("Enable CapsLang").as_ptr());
    let check = if indicator::is_enabled() { MF_CHECKED } else { 0 };
    AppendMenuW(menu, MF_STRING | check, INDICATOR_ID as usize, wide("Show language indicator").as_ptr());
    // Greyed out while the indicator is off, since it has no effect then.
    let grey = if indicator::is_enabled() { 0 } else { MF_GRAYED };
    let check = if indicator::click_enabled() { MF_CHECKED } else { 0 };
    AppendMenuW(menu, MF_STRING | check | grey, CLICK_ID as usize, wide("Show on click").as_ptr());
    let modifier_menu = CreatePopupMenu();
    for &(id, text, _, bit) in MODIFIERS.iter() {
        let check = if keyboard::modifier_mask() & bit != 0 { MF_CHECKED } else { 0 };
        AppendMenuW(modifier_menu, MF_STRING | check, id as usize, wide(text).as_ptr());
    }
    AppendMenuW(menu, MF_POPUP, modifier_menu as usize, wide("Use normal Caps Lock when holding").as_ptr());
    let startup_menu = CreatePopupMenu();
    let current = startup::from_number(settings::get("Startup", 0)).number();
    for (i, text) in STARTUP_TEXT.iter().enumerate() {
        let check = if i as u32 == current { MF_CHECKED } else { 0 };
        let id = STARTUP_IDS.start + i as u32;
        AppendMenuW(startup_menu, MF_STRING | check, id as usize, wide(text).as_ptr());
    }
    AppendMenuW(menu, MF_POPUP, startup_menu as usize, wide("Start with Windows").as_ptr());
    AppendMenuW(menu, MF_STRING, EXIT_ID as usize, wide("Exit").as_ptr());
    let mut point: POINT = std::mem::zeroed();
    GetCursorPos(&mut point);
    // Required so the menu closes when the user clicks elsewhere.
    SetForegroundWindow(hwnd);
    TrackPopupMenu(menu, TPM_RIGHTBUTTON, point.x, point.y, 0, hwnd, null());
    PostMessageW(hwnd, WM_NULL, 0, 0);
    DestroyMenu(menu);
}

/// Applies the chosen Start with Windows level and saves it only when the change succeeded.
fn choose_startup(id: u32) {
    let level = startup::from_number(id - STARTUP_IDS.start);
    if startup::apply(level) {
        settings::set("Startup", level.number());
    }
}

/// Flips the chosen modifier's bit, applies it at once and saves it.
unsafe fn toggle_modifier(id: u32) {
    if let Some(&(_, _, name, bit)) = MODIFIERS.iter().find(|m| m.0 == id) {
        let mask = keyboard::modifier_mask() ^ bit;
        keyboard::set_modifier_mask(mask);
        settings::set(name, ((mask & bit) != 0) as u32);
    }
}

unsafe fn add_icon(hwnd: HWND) {
    Shell_NotifyIconW(NIM_ADD, &icon_data(hwnd));
}

unsafe fn icon_data(hwnd: HWND) -> NOTIFYICONDATAW {
    let mut data: NOTIFYICONDATAW = std::mem::zeroed();
    data.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    data.hWnd = hwnd;
    data.uID = 1;
    data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.uCallbackMessage = WM_TRAY;
    data.hIcon = load_icon();
    for (slot, unit) in data.szTip.iter_mut().zip("CapsLang".encode_utf16()) {
        *slot = unit;
    }
    data
}

/// Loads the logo embedded as icon resource 1 at the small icon size, or the stock icon when that fails.
unsafe fn load_icon() -> HICON {
    let instance = GetModuleHandleW(null_mut());
    let icon = LoadImageW(
        instance,
        1usize as *const u16,
        IMAGE_ICON,
        GetSystemMetrics(SM_CXSMICON),
        GetSystemMetrics(SM_CYSMICON),
        LR_DEFAULTCOLOR,
    );
    if icon.is_null() {
        LoadIconW(null_mut(), IDI_APPLICATION)
    } else {
        icon as HICON
    }
}

/// Encodes a string as a null-terminated UTF-16 buffer for Win32 calls.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}
