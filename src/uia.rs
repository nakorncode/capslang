//! Text caret through UI Automation, for apps that report none in the older ways (terminals, the
//! Windows search box). `windows-sys` has no COM interfaces, so the few vtables used are declared
//! here, in the slot order of `UIAutomationClient.h`.

use std::cell::Cell;
use std::ffi::c_void;
use std::ptr::{null_mut, NonNull};

use windows_sys::core::{GUID, HRESULT};
use windows_sys::Win32::Foundation::{RECT, S_OK};
use windows_sys::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER, SAFEARRAY};
use windows_sys::Win32::System::Ole::{SafeArrayAccessData, SafeArrayDestroy, SafeArrayGetUBound, SafeArrayUnaccessData};

const CLSID_UIAUTOMATION: GUID = GUID::from_u128(0xff48dba4_60ef_4201_aa87_54103eef594e);
const IID_UIAUTOMATION: GUID = GUID::from_u128(0x30cbe57d_d9d0_452a_ab13_7ac5ac4825ee);
const IID_TEXT_PATTERN: GUID = GUID::from_u128(0x32eba289_3583_42c9_9c59_3b6d9a1e9b6a);
const TEXT_PATTERN_ID: i32 = 10014;
const EDIT_CONTROL: i32 = 50004;
/// What Windows Terminal reports for its text area.
const TEXT_CONTROL: i32 = 50020;
const UNIT_CHARACTER: i32 = 0;

/// A COM interface pointer, released when dropped.
struct Com(NonNull<c_void>);

impl Com {
    /// Runs a call that hands out an interface through its out pointer.
    unsafe fn out(call: impl FnOnce(*mut *mut c_void) -> HRESULT) -> Option<Com> {
        let mut object = null_mut();
        let hr = call(&mut object);
        let object = NonNull::new(object)?;
        let com = Com(object);
        (hr == S_OK).then_some(com)
    }

    fn raw(&self) -> *mut c_void {
        self.0.as_ptr()
    }

    /// The method in vtable `slot`, as the function type `F`.
    unsafe fn method<F: Copy>(&self, slot: usize) -> F {
        let vtbl = *(self.raw() as *const *const *const c_void);
        std::mem::transmute_copy(&*vtbl.add(slot))
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        unsafe {
            let release: unsafe extern "system" fn(*mut c_void) -> u32 = self.method(2);
            release(self.raw());
        }
    }
}

type OutObject = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT;
type OutNumber = unsafe extern "system" fn(*mut c_void, *mut i32) -> HRESULT;
type PatternAs = unsafe extern "system" fn(*mut c_void, i32, *const GUID, *mut *mut c_void) -> HRESULT;
type ElementAt = unsafe extern "system" fn(*mut c_void, i32, *mut *mut c_void) -> HRESULT;
type Expand = unsafe extern "system" fn(*mut c_void, i32) -> HRESULT;
type Rectangles = unsafe extern "system" fn(*mut c_void, *mut *mut SAFEARRAY) -> HRESULT;

thread_local! {
    /// The automation object, made on first use and kept for the life of the thread.
    static AUTOMATION: Cell<Option<&'static Com>> = const { Cell::new(None) };
}

unsafe fn automation() -> Option<&'static Com> {
    if let Some(made) = AUTOMATION.get() {
        return Some(made);
    }
    let made = Com::out(|out| {
        CoCreateInstance(&CLSID_UIAUTOMATION, null_mut(), CLSCTX_INPROC_SERVER, &IID_UIAUTOMATION, out)
    })?;
    let made: &'static Com = Box::leak(Box::new(made));
    AUTOMATION.set(Some(made));
    Some(made)
}

/// Screen rectangle of the caret in the focused text box or terminal. The calling thread must have
/// COM initialised and be per-monitor DPI aware.
pub fn caret_rect() -> Option<RECT> {
    unsafe {
        let automation = automation()?;
        // IUIAutomation::GetFocusedElement
        let focused: OutObject = automation.method(8);
        let element = Com::out(|out| focused(automation.raw(), out))?;
        // get_CurrentControlType. Read-only documents, such as a web page, have a selection too.
        let control_type: OutNumber = element.method(21);
        let mut kind = 0;
        if control_type(element.raw(), &mut kind) != S_OK || !matches!(kind, EDIT_CONTROL | TEXT_CONTROL) {
            return None;
        }
        // GetCurrentPatternAs
        let pattern_as: PatternAs = element.method(14);
        let pattern = Com::out(|out| pattern_as(element.raw(), TEXT_PATTERN_ID, &IID_TEXT_PATTERN, out))?;
        // IUIAutomationTextPattern::GetSelection
        let selection: OutObject = pattern.method(5);
        let ranges = Com::out(|out| selection(pattern.raw(), out))?;
        let length: OutNumber = ranges.method(3);
        let mut count = 0;
        if length(ranges.raw(), &mut count) != S_OK || count < 1 {
            return None;
        }
        let at: ElementAt = ranges.method(4);
        let range = Com::out(|out| at(ranges.raw(), 0, out))?;
        if let Some(rect) = first_rect(&range) {
            return Some(rect);
        }
        // An empty selection often has no rectangle: take the left edge of the character at it.
        let clone: OutObject = range.method(3);
        let character = Com::out(|out| clone(range.raw(), out))?;
        let expand: Expand = character.method(6);
        if expand(character.raw(), UNIT_CHARACTER) != S_OK {
            return None;
        }
        first_rect(&character).map(|rect| RECT { right: rect.left.saturating_add(1), ..rect })
    }
}

/// The first bounding rectangle of a text range.
unsafe fn first_rect(range: &Com) -> Option<RECT> {
    let rectangles: Rectangles = range.method(10);
    let mut array: *mut SAFEARRAY = null_mut();
    if rectangles(range.raw(), &mut array) != S_OK || array.is_null() {
        return None;
    }
    let mut rect = None;
    let mut last = -1;
    let mut data: *mut c_void = null_mut();
    // Four doubles for each rectangle: left, top, width, height.
    if SafeArrayGetUBound(array, 1, &mut last) == S_OK && last >= 3 && SafeArrayAccessData(array, &mut data) == S_OK {
        let v = std::slice::from_raw_parts(data as *const f64, 4);
        rect = to_rect(v[0], v[1], v[2], v[3]);
        SafeArrayUnaccessData(array);
    }
    SafeArrayDestroy(array);
    rect
}

/// A rectangle from UI Automation's numbers. None when it has no height.
fn to_rect(left: f64, top: f64, width: f64, height: f64) -> Option<RECT> {
    if !(height >= 1.0 && left.is_finite() && top.is_finite()) {
        return None;
    }
    let (left, top) = (left.round() as i32, top.round() as i32);
    Some(RECT {
        left,
        top,
        right: left.saturating_add(width.max(1.0).round() as i32),
        bottom: top.saturating_add(height.round() as i32),
    })
}

#[cfg(test)]
mod tests {
    use super::to_rect;

    #[test]
    fn uia_rect_from_position_and_size() {
        let r = to_rect(864.0, 309.0, 1.0, 24.0).unwrap();
        assert_eq!((r.left, r.top, r.right, r.bottom), (864, 309, 865, 333));
    }

    #[test]
    fn uia_rect_without_height_is_none() {
        assert!(to_rect(1.0, 2.0, 3.0, 0.0).is_none());
    }
}
