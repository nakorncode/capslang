//! Layered click-through window that shows a rendered pill at a screen position.

use std::ffi::c_void;
use std::iter::once;
use std::mem::{size_of, zeroed};
use std::ptr::{copy_nonoverlapping, null, null_mut};

use crate::render::Picture;

use windows_sys::Win32::Foundation::{HWND, POINT, RECT, SIZE, S_OK};
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, GetMonitorInfoW,
    MonitorFromRect, ReleaseDC, SelectObject, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER,
    BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
use windows_sys::Win32::UI::HiDpi::{
    GetDpiForMonitor, SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    MDT_EFFECTIVE_DPI,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, SetWindowPos, ShowWindow,
    UpdateLayeredWindow, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SW_HIDE, SW_SHOWNOACTIVATE, ULW_ALPHA, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

/// Window class of the indicator.
const CLASS_NAME: &str = "CapsLangIndicator";
/// Least height of a caret, in pixels at 100% scale.
const MIN_LINE_DIP: f32 = 18.0;

/// Gives a caret at least the height of a line of text. Some apps (LINE) report a 2 pixel caret at
/// the top of the line, and a pill placed below that covers what is being typed.
pub fn line_box(caret: RECT, scale: f32) -> RECT {
    let least = (MIN_LINE_DIP * scale).round() as i32;
    RECT {
        bottom: caret.bottom.max(caret.top.saturating_add(least)),
        ..caret
    }
}

/// Places the picture so its capsule is centred on the caret, `gap` below the caret. The capsule
/// goes above the caret when it would leave the work area, and is kept inside the work area
/// horizontally. `pill` is the capsule inside the picture. Returns the picture's top-left.
pub fn place(caret: &RECT, pill: &RECT, work: &RECT, gap: i32) -> POINT {
    let width = pill.right - pill.left;
    let height = pill.bottom - pill.top;
    let centre = (caret.left + caret.right) / 2;
    let mut left = centre - width / 2;
    let mut top = caret.bottom + gap;
    if top + height > work.bottom {
        top = caret.top - gap - height;
    }
    left = left.min(work.right - width).max(work.left);
    POINT {
        x: left - pill.left,
        y: top - pill.top,
    }
}

/// A hidden layered window that shows pictures on the thread that created it.
pub struct Overlay {
    hwnd: HWND,
}

impl Overlay {
    /// Creates the window on the calling thread. None when Windows refuses it.
    ///
    /// The thread stays per-monitor DPI aware afterwards: the process declares no awareness, and
    /// `show` and `monitor_for` must work in the same physical pixels as the caret rectangle.
    pub fn new() -> Option<Overlay> {
        unsafe {
            SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let instance = GetModuleHandleW(null_mut());
            let class_name = wide(CLASS_NAME);
            let mut class: WNDCLASSW = zeroed();
            class.lpfnWndProc = Some(DefWindowProcW);
            class.hInstance = instance;
            class.lpszClassName = class_name.as_ptr();
            // Fails harmlessly when the class already exists.
            RegisterClassW(&class);
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
                class_name.as_ptr(),
                class_name.as_ptr(),
                WS_POPUP,
                0,
                0,
                1,
                1,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            if hwnd.is_null() {
                None
            } else {
                Some(Overlay { hwnd })
            }
        }
    }

    /// Shows `picture` with its top-left at `at` in screen pixels, at `opacity` (0 to 255).
    pub fn show(&self, picture: &Picture, at: POINT, opacity: u8) {
        unsafe {
            let screen = GetDC(null_mut());
            let memory = CreateCompatibleDC(screen);
            let mut info: BITMAPINFO = zeroed();
            info.bmiHeader = BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: picture.width,
                biHeight: -picture.height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            };
            let mut bits: *mut c_void = null_mut();
            let mut updated = false;
            let bitmap = CreateDIBSection(memory, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if !bitmap.is_null() && !bits.is_null() && picture.pixels.len() == (picture.width * picture.height) as usize {
                copy_nonoverlapping(picture.pixels.as_ptr(), bits as *mut u32, picture.pixels.len());
                let old = SelectObject(memory, bitmap);
                let size = SIZE {
                    cx: picture.width,
                    cy: picture.height,
                };
                let source = POINT { x: 0, y: 0 };
                let blend = BLENDFUNCTION {
                    BlendOp: AC_SRC_OVER as u8,
                    BlendFlags: 0,
                    SourceConstantAlpha: opacity,
                    AlphaFormat: AC_SRC_ALPHA as u8,
                };
                updated = UpdateLayeredWindow(
                    self.hwnd, screen, &at, &size, memory, &source, 0, &blend, ULW_ALPHA,
                ) != 0;
                SelectObject(memory, old);
                DeleteObject(bitmap);
            }
            DeleteDC(memory);
            ReleaseDC(null_mut(), screen);
            // Without a successful update the window would show stale content.
            if updated {
                ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
                SetWindowPos(
                    self.hwnd,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
        }
    }

    /// Hides the window without destroying it.
    pub fn hide(&self) {
        unsafe {
            ShowWindow(self.hwnd, SW_HIDE);
        }
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.hwnd);
        }
    }
}

/// True when Windows apps use the dark theme. Light when the setting is missing.
pub fn dark_theme() -> bool {
    let subkey = wide("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
    let value = wide("AppsUseLightTheme");
    let mut data: u32 = 1;
    let mut size = size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_DWORD,
            null_mut(),
            &mut data as *mut u32 as *mut c_void,
            &mut size,
        )
    };
    status == 0 && data == 0
}

/// Work area of the monitor nearest to `rect`, and that monitor's scale (effective DPI / 96).
/// Call it on the thread that created the `Overlay`, or the answer is in scaled coordinates.
/// Falls back to `rect` as the work area and scale 1 when Windows does not answer.
pub fn monitor_for(rect: &RECT) -> (RECT, f32) {
    unsafe {
        let monitor = MonitorFromRect(rect, MONITOR_DEFAULTTONEAREST);
        let mut info: MONITORINFO = zeroed();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        let work = if GetMonitorInfoW(monitor, &mut info) != 0 {
            info.rcWork
        } else {
            RECT {
                left: rect.left,
                top: rect.top,
                right: rect.right,
                bottom: rect.bottom,
            }
        };
        let (mut dpi_x, mut dpi_y) = (0u32, 0u32);
        let scale = if GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) == S_OK && dpi_x > 0 {
            dpi_x as f32 / 96.0
        } else {
            1.0
        };
        (work, scale)
    }
}

/// Encodes a string as a null-terminated UTF-16 buffer for Win32 calls.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(once(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::{line_box, place};
    use windows_sys::Win32::Foundation::RECT;

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT {
            left,
            top,
            right,
            bottom,
        }
    }

    const PILL: RECT = RECT {
        left: 12,
        top: 12,
        right: 92,
        bottom: 40,
    };
    const WORK: RECT = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };

    #[test]
    fn overlay_line_box_lengthens_only_a_short_caret() {
        assert_eq!(line_box(rect(10, 100, 12, 102), 1.5).bottom, 127);
        assert_eq!(line_box(rect(10, 100, 12, 140), 1.5).bottom, 140);
    }

    #[test]
    fn overlay_place_puts_capsule_below_caret_centred() {
        let p = place(&rect(100, 50, 102, 70), &PILL, &WORK, 6);
        assert_eq!((p.x, p.y), (49, 64));
    }

    #[test]
    fn overlay_place_flips_above_caret_near_bottom_edge() {
        let p = place(&rect(100, 1060, 102, 1078), &PILL, &WORK, 6);
        assert_eq!(p.y, 1026 - 12);
    }

    #[test]
    fn overlay_place_clamps_to_left_edge() {
        let p = place(&rect(5, 50, 7, 70), &PILL, &WORK, 6);
        assert_eq!(p.x, -12);
    }

    #[test]
    fn overlay_place_clamps_to_right_edge() {
        let p = place(&rect(1900, 50, 1902, 70), &PILL, &WORK, 6);
        assert_eq!(p.x, 1840 - 12);
    }
}
