use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};

use windows_sys::core::{GUID, HRESULT};
use windows_sys::Win32::Foundation::{HWND, POINT, RECT, S_OK};
use windows_sys::Win32::Globalization::{GetLocaleInfoW, LOCALE_SISO639LANGNAME};
use windows_sys::Win32::Graphics::Gdi::{
    ClientToScreen, GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows_sys::Win32::System::Variant::{VARIANT, VT_I4};
use windows_sys::Win32::UI::Accessibility::AccessibleObjectFromWindow;
use windows_sys::Win32::UI::HiDpi::{
    GetWindowDpiAwarenessContext, LogicalToPhysicalPointForPerMonitorDPI, SetThreadDpiAwarenessContext,
    DPI_AWARENESS_CONTEXT, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::Input::Ime::ImmGetDefaultIMEWnd;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetKeyboardLayout, GetKeyboardLayoutList, HKL};
use windows_sys::Win32::UI::Shell::{
    SHQueryUserNotificationState, QUERY_USER_NOTIFICATION_STATE, QUNS_BUSY, QUNS_PRESENTATION_MODE,
    QUNS_RUNNING_D3D_FULL_SCREEN,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, GetClassNameW, GetClipCursor, GetForegroundWindow, GetGUIThreadInfo, GetShellWindow,
    GetSystemMetrics, GetWindowLongW, GetWindowRect, GetWindowThreadProcessId, IsHungAppWindow, IsIconic,
    IsZoomed, CHILDID_SELF, GUITHREADINFO, GWL_STYLE, OBJID_CARET, SM_CXVIRTUALSCREEN,
    SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, WS_CAPTION,
};

use crate::uia;

/// Installed layouts as two-letter codes, and which one the focused window uses.
pub struct Languages {
    pub labels: Vec<String>,
    pub current: usize,
}

/// Interface id of IAccessible.
const IID_IACCESSIBLE: GUID = GUID {
    data1: 0x618736E0,
    data2: 0x3C3D,
    data3: 0x11CF,
    data4: [0x81, 0x0C, 0x00, 0xAA, 0x00, 0x38, 0x9B, 0x71],
};

/// Vtable of IAccessible. Only the slots used here are named; the rest are padding.
#[repr(C)]
struct AccessibleVtbl {
    query_interface: usize,
    add_ref: usize,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    /// IDispatch: GetTypeInfoCount, GetTypeInfo, GetIDsOfNames, Invoke.
    dispatch: [usize; 4],
    /// get_accParent up to accSelect, 15 slots.
    before_location: [usize; 15],
    acc_location: unsafe extern "system" fn(*mut c_void, *mut i32, *mut i32, *mut i32, *mut i32, VARIANT) -> HRESULT,
}

/// Puts the calling thread in a DPI awareness context until dropped. The process declares none, so
/// without this Windows answers in scaled coordinates.
struct DpiScope(DPI_AWARENESS_CONTEXT);

impl DpiScope {
    fn enter(context: DPI_AWARENESS_CONTEXT) -> Self {
        DpiScope(unsafe { SetThreadDpiAwarenessContext(context) })
    }
}

impl Drop for DpiScope {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { SetThreadDpiAwarenessContext(self.0) };
        }
    }
}

/// Reads the installed layouts and the one the focused window uses.
/// None when there are fewer than two layouts or the focused one is not among them.
pub fn languages() -> Option<Languages> {
    let layouts = installed_layouts();
    if layouts.len() < 2 {
        return None;
    }
    let thread = focused_thread();
    if thread == 0 {
        return None;
    }
    let active = unsafe { GetKeyboardLayout(thread) };
    let current = layouts.iter().position(|&hkl| hkl == active)?;
    let labels = layouts.iter().map(|&hkl| layout_label(hkl)).collect();
    Some(Languages { labels, current })
}

/// Screen rectangle of the text caret in physical pixels, if the foreground app reports one.
pub fn caret_rect() -> Option<RECT> {
    let _physical = DpiScope::enter(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    unsafe {
        let mut info: GUITHREADINFO = zeroed();
        info.cbSize = size_of::<GUITHREADINFO>() as u32;
        if GetGUIThreadInfo(0, &mut info) == 0 {
            return None;
        }
        let focus = if info.hwndFocus.is_null() {
            info.hwndActive
        } else {
            info.hwndFocus
        };
        let found = if !info.hwndCaret.is_null() && info.rcCaret.bottom > info.rcCaret.top {
            Some(client_to_physical(info.hwndCaret, info.rcCaret))
        } else if IsHungAppWindow(focus) != 0 {
            // Both queries below call into the app and would wait for it.
            None
        } else {
            msaa_caret(focus).or_else(uia::caret_rect)
        };
        found.map(|caret| clear_of_shell(caret))
    }
}

/// Caret that the focused window reports through IAccessible.
unsafe fn msaa_caret(target: HWND) -> Option<RECT> {
    if target.is_null() {
        return None;
    }
    accessible_caret_location(target)
}

/// The Start menu and the search box are drawn above every normal topmost window, so a pill inside
/// them would be hidden. Stretch the caret from the top of that window to the bottom of the screen,
/// which leaves no room below and puts the pill just above the window.
unsafe fn clear_of_shell(caret: RECT) -> RECT {
    let window = GetForegroundWindow();
    let mut bounds: RECT = zeroed();
    // A store app's window is an ApplicationFrameWindow; a bare CoreWindow in front is the shell's.
    if window.is_null()
        || class_name(window) != "Windows.UI.Core.CoreWindow"
        || GetWindowRect(window, &mut bounds) == 0
    {
        return caret;
    }
    let mut info: MONITORINFO = zeroed();
    info.cbSize = size_of::<MONITORINFO>() as u32;
    if GetMonitorInfoW(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST), &mut info) == 0 {
        return caret;
    }
    RECT {
        top: bounds.top.min(caret.top),
        bottom: info.rcMonitor.bottom,
        ..caret
    }
}

/// True when the indicator must stay hidden: a full-screen or presentation state, a foreground
/// window that covers its monitor, or a confined mouse pointer.
pub fn suppressed() -> bool {
    let _physical = DpiScope::enter(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    unsafe {
        let mut state: QUERY_USER_NOTIFICATION_STATE = 0;
        if SHQueryUserNotificationState(&mut state) == S_OK
            && matches!(state, QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE)
        {
            return true;
        }
        foreground_covers_monitor() || pointer_confined()
    }
}

/// True when `window` covers all of `monitor`.
pub fn covers(window: &RECT, monitor: &RECT) -> bool {
    window.left <= monitor.left
        && window.top <= monitor.top
        && window.right >= monitor.right
        && window.bottom >= monitor.bottom
}

/// True when the pointer clip rectangle is strictly smaller than the virtual screen.
pub fn confined(clip: &RECT, screen: &RECT) -> bool {
    (clip.right - clip.left) < (screen.right - screen.left)
        || (clip.bottom - clip.top) < (screen.bottom - screen.top)
}

/// Upper-cases a language name into a label, or gives "??" for an empty name.
fn label_code(name: &str) -> String {
    if name.is_empty() {
        "??".to_string()
    } else {
        name.to_uppercase()
    }
}

/// Every installed keyboard layout, in Windows order.
fn installed_layouts() -> Vec<HKL> {
    unsafe {
        let count = GetKeyboardLayoutList(0, null_mut());
        if count <= 0 {
            return Vec::new();
        }
        let mut layouts: Vec<HKL> = vec![null_mut(); count as usize];
        let filled = GetKeyboardLayoutList(count, layouts.as_mut_ptr());
        layouts.truncate(filled.max(0) as usize);
        layouts
    }
}

/// Two-letter code of the layout's language, or "??" when Windows does not name it.
fn layout_label(hkl: HKL) -> String {
    let langid = (hkl as usize & 0xFFFF) as u32;
    let mut buf = [0u16; 16];
    let len = unsafe {
        GetLocaleInfoW(langid, LOCALE_SISO639LANGNAME, buf.as_mut_ptr(), buf.len() as i32)
    };
    let name = if len > 1 {
        String::from_utf16_lossy(&buf[..(len as usize - 1)])
    } else {
        String::new()
    };
    label_code(&name)
}

/// Thread whose keyboard layout the focused window uses; 0 when there is no foreground window.
fn focused_thread() -> u32 {
    unsafe {
        let foreground = GetForegroundWindow();
        if foreground.is_null() {
            return 0;
        }
        match class_name(foreground).as_str() {
            "ApplicationFrameWindow" => {
                let core = find_child(foreground, "Windows.UI.Core.CoreWindow");
                if !core.is_null() {
                    return thread_of(core);
                }
            }
            "ConsoleWindowClass" => {
                let ime = ImmGetDefaultIMEWnd(foreground);
                if !ime.is_null() {
                    return thread_of(ime);
                }
            }
            _ => {}
        }
        let thread = thread_of(foreground);
        let mut info: GUITHREADINFO = zeroed();
        info.cbSize = size_of::<GUITHREADINFO>() as u32;
        if GetGUIThreadInfo(thread, &mut info) != 0 && !info.hwndFocus.is_null() {
            return thread_of(info.hwndFocus);
        }
        thread
    }
}

/// Thread that created `window`.
unsafe fn thread_of(window: HWND) -> u32 {
    GetWindowThreadProcessId(window, null_mut())
}

/// Class name of `window`, or an empty string.
unsafe fn class_name(window: HWND) -> String {
    let mut buf = [0u16; 256];
    let len = GetClassNameW(window, buf.as_mut_ptr(), buf.len() as i32);
    String::from_utf16_lossy(&buf[..len.clamp(0, buf.len() as i32) as usize])
}

/// First child window of `parent` with the given class name, or null.
unsafe fn find_child(parent: HWND, class: &str) -> HWND {
    let class: Vec<u16> = class.encode_utf16().chain(std::iter::once(0)).collect();
    FindWindowExW(parent, null_mut(), class.as_ptr(), null())
}

/// Converts a rectangle in `window`'s client pixels to physical screen pixels.
unsafe fn client_to_physical(window: HWND, client: RECT) -> RECT {
    let _logical = DpiScope::enter(GetWindowDpiAwarenessContext(window));
    let mut top_left = POINT {
        x: client.left,
        y: client.top,
    };
    let mut bottom_right = POINT {
        x: client.right,
        y: client.bottom,
    };
    ClientToScreen(window, &mut top_left);
    ClientToScreen(window, &mut bottom_right);
    LogicalToPhysicalPointForPerMonitorDPI(window, &mut top_left);
    LogicalToPhysicalPointForPerMonitorDPI(window, &mut bottom_right);
    RECT {
        left: top_left.x,
        top: top_left.y,
        right: bottom_right.x,
        bottom: bottom_right.y,
    }
}

/// Caret location that `target` reports through IAccessible, in screen pixels.
unsafe fn accessible_caret_location(target: HWND) -> Option<RECT> {
    let mut object: *mut c_void = null_mut();
    let hr = AccessibleObjectFromWindow(target, OBJID_CARET as u32, &IID_IACCESSIBLE, &mut object);
    if hr != S_OK || object.is_null() {
        return None;
    }
    let vtbl = *(object as *const *const AccessibleVtbl);
    let (mut left, mut top, mut width, mut height) = (0i32, 0i32, 0i32, 0i32);
    let mut child: VARIANT = zeroed();
    child.Anonymous.Anonymous.vt = VT_I4;
    child.Anonymous.Anonymous.Anonymous.lVal = CHILDID_SELF as i32;
    let hr = ((*vtbl).acc_location)(object, &mut left, &mut top, &mut width, &mut height, child);
    ((*vtbl).release)(object);
    if hr != S_OK || height <= 0 || width < 1 {
        return None;
    }
    Some(RECT {
        left,
        top,
        right: left.saturating_add(width),
        bottom: top.saturating_add(height),
    })
}

/// True when the foreground window is a full-screen window, not the desktop, a minimised window
/// or a maximised window with a caption.
unsafe fn foreground_covers_monitor() -> bool {
    let window = GetForegroundWindow();
    if window.is_null() || window == GetShellWindow() || IsIconic(window) != 0 {
        return false;
    }
    let class = class_name(window);
    if class == "Progman" || class == "WorkerW" {
        return false;
    }
    let style = GetWindowLongW(window, GWL_STYLE) as u32;
    if IsZoomed(window) != 0 && (style & WS_CAPTION) == WS_CAPTION {
        return false;
    }
    let mut bounds: RECT = zeroed();
    if GetWindowRect(window, &mut bounds) == 0 {
        return false;
    }
    let monitor = MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST);
    let mut info: MONITORINFO = zeroed();
    info.cbSize = size_of::<MONITORINFO>() as u32;
    if GetMonitorInfoW(monitor, &mut info) == 0 {
        return false;
    }
    covers(&bounds, &info.rcMonitor)
}

/// True when the mouse pointer is confined to a part of the virtual screen.
unsafe fn pointer_confined() -> bool {
    let mut clip: RECT = zeroed();
    if GetClipCursor(&mut clip) == 0 {
        return false;
    }
    let left = GetSystemMetrics(SM_XVIRTUALSCREEN);
    let top = GetSystemMetrics(SM_YVIRTUALSCREEN);
    let screen = RECT {
        left,
        top,
        right: left + GetSystemMetrics(SM_CXVIRTUALSCREEN),
        bottom: top + GetSystemMetrics(SM_CYVIRTUALSCREEN),
    };
    confined(&clip, &screen)
}

#[cfg(test)]
mod tests {
    use super::{confined, covers, label_code};
    use windows_sys::Win32::Foundation::RECT;

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn target_window_equal_to_monitor_covers_it() {
        assert!(covers(&rect(0, 0, 1920, 1080), &rect(0, 0, 1920, 1080)));
    }

    #[test]
    fn target_window_larger_than_monitor_covers_it() {
        assert!(covers(&rect(-10, -10, 1930, 1090), &rect(0, 0, 1920, 1080)));
    }

    #[test]
    fn target_window_smaller_than_monitor_does_not_cover_it() {
        assert!(!covers(&rect(100, 100, 800, 600), &rect(0, 0, 1920, 1080)));
    }

    #[test]
    fn target_window_missing_one_edge_does_not_cover_it() {
        assert!(!covers(&rect(0, 0, 1920, 1040), &rect(0, 0, 1920, 1080)));
    }

    #[test]
    fn target_pointer_clip_equal_to_screen_is_not_confined() {
        assert!(!confined(&rect(0, 0, 3840, 1080), &rect(0, 0, 3840, 1080)));
    }

    #[test]
    fn target_pointer_clip_larger_than_screen_is_not_confined() {
        assert!(!confined(&rect(-10, -10, 3850, 1090), &rect(0, 0, 3840, 1080)));
    }

    #[test]
    fn target_pointer_clip_smaller_in_both_sides_is_confined() {
        assert!(confined(&rect(100, 100, 500, 400), &rect(0, 0, 3840, 1080)));
    }

    #[test]
    fn target_pointer_clip_smaller_in_one_side_is_confined() {
        assert!(confined(&rect(0, 0, 3840, 500), &rect(0, 0, 3840, 1080)));
    }

    #[test]
    fn target_label_upper_cases_language_name() {
        assert_eq!(label_code("en"), "EN");
        assert_eq!(label_code("th"), "TH");
    }

    #[test]
    fn target_label_empty_name_gives_unknown() {
        assert_eq!(label_code(""), "??");
    }
}
