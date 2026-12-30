//! Language indicator: a small pill at the text caret that shows the input languages after a
//! CapsLock or Alt+Shift switch, or after a click. It runs on its own thread. The keyboard hook only posts a message there, so
//! the caret query never runs inside the low-level hook.

use std::mem::zeroed;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetForegroundWindow, GetMessageW, KillTimer, PeekMessageW, PostThreadMessageW, SetTimer,
    TranslateMessage, MSG, PM_NOREMOVE, WM_APP, WM_TIMER,
};

use crate::overlay::{self, Overlay};
use crate::render;
use crate::target;

/// Thread message: a language switch happened.
const WM_SWITCH: u32 = WM_APP + 1;
/// Thread message: the indicator was turned off, so hide the pill.
const WM_HIDE: u32 = WM_APP + 2;
/// Thread message: the left mouse button was released.
const WM_CLICK: u32 = WM_APP + 3;
/// Gap between the caret and the pill, in DIP.
const GAP_DIP: f32 = 6.0;
/// Wait between a switch and the first frame, in ms.
const DELAY_MS: f32 = 60.0;
/// Slide of the highlight, in ms.
const SLIDE_MS: f32 = 160.0;
/// Fade in of a pill that was hidden before the switch, in ms.
const FADE_IN_MS: f32 = 80.0;
/// Time after the switch when the fade out starts, in ms.
const HOLD_END_MS: f32 = 1200.0;
/// Fade out, in ms.
const FADE_OUT_MS: f32 = 200.0;
/// Time after the switch when the hold starts, in ms.
const HOLD_START_MS: f32 = DELAY_MS + SLIDE_MS;
/// Frame interval while the pill animates, in ms.
const FRAME_MS: u32 = 15;
/// Longest interval of the re-check during the hold, in ms.
const WATCH_MS: u32 = 100;
/// Wait between a click and the pill, in ms.
const CLICK_DELAY_MS: u32 = 120;
/// A click this soon after a key switch is ignored, in ms.
const CLICK_QUIET_MS: f32 = 500.0;

/// While false the indicator never shows.
static ENABLED: AtomicBool = AtomicBool::new(true);

/// While false a left click does not show the pill.
static CLICK: AtomicBool = AtomicBool::new(true);

/// Id of the indicator thread's message queue, or 0 before the thread is ready.
static THREAD: AtomicU32 = AtomicU32::new(0);

/// What the pill shows `elapsed` ms after a switch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step {
    /// Nothing is drawn yet: the wait after the switch.
    Wait,
    /// Drawn: highlight progress from 0 to 1 (eased) and window opacity from 0 to 255.
    Show { progress: f32, opacity: u8 },
    /// The timeline is over and the pill is hidden.
    Hide,
}

/// Ease-out curve: fast at first, slow at the end. `t` is clamped to 0..1.
fn ease_out(t: f32) -> f32 {
    let inv = 1.0 - t.clamp(0.0, 1.0);
    1.0 - inv * inv * inv
}

/// Timeline of one switch. `fade_in` is true when the pill was hidden before the switch.
pub fn timeline(elapsed: f32, fade_in: bool) -> Step {
    if elapsed < DELAY_MS {
        return Step::Wait;
    }
    if elapsed >= HOLD_END_MS + FADE_OUT_MS {
        return Step::Hide;
    }
    let since = elapsed - DELAY_MS;
    let progress = ease_out(since / SLIDE_MS);
    let mut opacity = 1.0f32;
    if fade_in {
        opacity *= (since / FADE_IN_MS).clamp(0.0, 1.0);
    }
    if elapsed >= HOLD_END_MS {
        opacity *= 1.0 - (elapsed - HOLD_END_MS) / FADE_OUT_MS;
    }
    Step::Show {
        progress,
        opacity: (opacity.clamp(0.0, 1.0) * 255.0).round() as u8,
    }
}

/// True when a click may show the pill: no key switch happened within `CLICK_QUIET_MS`.
/// `since_switch_ms` is None when no key switch has happened yet.
pub fn click_allowed(since_switch_ms: Option<f32>) -> bool {
    match since_switch_ms {
        Some(ms) => ms >= CLICK_QUIET_MS,
        None => true,
    }
}

/// Milliseconds until the next frame: every 15 ms while the highlight slides or the pill fades,
/// and at most every 100 ms during the hold, so that a change is noticed soon.
pub fn next_frame_ms(elapsed: f32) -> u32 {
    if elapsed < HOLD_START_MS || elapsed >= HOLD_END_MS {
        FRAME_MS
    } else {
        ((HOLD_END_MS - elapsed).ceil() as u32).clamp(1, WATCH_MS)
    }
}

/// Turns the indicator on or off. Turning it off hides a pill that is showing.
pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
    if !on {
        post(WM_HIDE);
    }
}

/// Reports whether the indicator is on.
pub fn is_enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

/// Turns the click pill on or off. It does not hide a pill that is showing.
pub fn set_click(on: bool) {
    CLICK.store(on, Ordering::Relaxed);
}

/// Reports whether a left click shows the pill.
pub fn click_enabled() -> bool {
    CLICK.load(Ordering::Relaxed)
}

/// Called by the keyboard hook after a CapsLock or Alt+Shift switch. It only posts a message and never blocks.
pub fn switched() {
    if is_enabled() {
        post(WM_SWITCH);
    }
}

/// Called by the mouse hook after a left button release. It only posts a message and never blocks.
pub fn clicked() {
    if is_enabled() && click_enabled() {
        post(WM_CLICK);
    }
}

/// Starts the indicator thread. It runs until the process exits.
pub fn start() {
    std::thread::spawn(run);
}

/// Posts a message to the indicator thread once it is ready.
fn post(message: u32) {
    let thread = THREAD.load(Ordering::Relaxed);
    if thread != 0 {
        unsafe {
            PostThreadMessageW(thread, message, 0, 0);
        }
    }
}

/// Thread body: creates the overlay and runs the message loop.
fn run() {
    unsafe {
        CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
    }
    // Overlay::new also makes this thread per-monitor DPI aware, so every monitor and show call
    // below works in the same physical pixels as the caret rectangle.
    let Some(overlay) = Overlay::new() else {
        return;
    };
    let mut msg: MSG = unsafe { zeroed() };
    unsafe {
        // Creates the message queue, so that PostThreadMessageW can reach this thread.
        PeekMessageW(&mut msg, null_mut(), 0, 0, PM_NOREMOVE);
        THREAD.store(GetCurrentThreadId(), Ordering::Relaxed);
    }
    let mut state = State::new(overlay);
    unsafe {
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            match msg.message {
                WM_SWITCH => state.on_switch(),
                WM_HIDE => state.on_hide(),
                WM_CLICK => state.on_click(),
                WM_TIMER if msg.hwnd.is_null() => state.on_timer(msg.wParam),
                _ => {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        }
    }
}

/// A timer of the calling thread. Windows ignores the id asked for when a timer has no window and
/// picks its own, so the id it returns is kept here to match `WM_TIMER` and to stop the timer.
#[derive(Default)]
struct Timer {
    /// Id from `SetTimer`, or 0 while the timer is stopped.
    id: usize,
}

impl Timer {
    /// Starts the timer, or restarts it with a new interval when it is running.
    fn set(&mut self, ms: u32) {
        self.id = unsafe { SetTimer(null_mut(), self.id, ms, None) };
    }

    fn kill(&mut self) {
        if self.id != 0 {
            unsafe {
                KillTimer(null_mut(), self.id);
            }
            self.id = 0;
        }
    }

    /// True when a `WM_TIMER` with this id comes from this timer.
    fn is(&self, id: usize) -> bool {
        self.id != 0 && self.id == id
    }
}

/// Animation of one switch.
#[derive(Clone, Copy)]
struct Anim {
    /// Time of the switch. The timeline counts from here.
    at: Instant,
    /// Highlight position where the slide starts, in segments.
    from: f32,
    /// Highlight position where the slide ends, in segments.
    to: f32,
    /// True when the pill was hidden before the switch.
    fade_in: bool,
}

/// What the pill is drawn with, fixed at the start of a switch.
struct Shown {
    /// Foreground window the pill belongs to; the pill hides when another one takes over.
    window: HWND,
    caret: RECT,
    work: RECT,
    scale: f32,
    labels: Vec<String>,
    dark: bool,
}

/// State of the indicator thread. Only that thread touches it.
struct State {
    overlay: Overlay,
    /// Time of the latest switch.
    switched_at: Instant,
    /// Waits after a switch before the pill is checked and shown.
    delay: Timer,
    /// Waits after a click before the pill is checked and shown.
    click: Timer,
    /// Drives the frames of the pill.
    frames: Timer,
    /// True once a key switch has happened since the program started.
    switched: bool,
    shown: Option<Shown>,
    anim: Option<Anim>,
    /// True while the pill is on screen, including while it fades out.
    visible: bool,
    /// Highlight position last drawn, in segments.
    drawn: f32,
}

impl State {
    fn new(overlay: Overlay) -> State {
        State {
            overlay,
            switched_at: Instant::now(),
            delay: Timer::default(),
            click: Timer::default(),
            frames: Timer::default(),
            switched: false,
            shown: None,
            anim: None,
            visible: false,
            drawn: 0.0,
        }
    }

    /// Starts the wait after a switch. A switch during a wait restarts it, and a switch wins over a pending click.
    fn on_switch(&mut self) {
        self.switched = true;
        self.switched_at = Instant::now();
        self.click.kill();
        self.delay.set(DELAY_MS as u32);
    }

    /// Starts the wait after a left click, unless the indicator or the click option is off or a key switch was just now.
    fn on_click(&mut self) {
        if !is_enabled() || !click_enabled() {
            return;
        }
        let since = self
            .switched
            .then(|| self.switched_at.elapsed().as_secs_f32() * 1000.0);
        if click_allowed(since) {
            self.click.set(CLICK_DELAY_MS);
        }
    }

    fn on_hide(&mut self) {
        self.delay.kill();
        self.click.kill();
        self.hide();
    }

    fn on_timer(&mut self, id: usize) {
        if self.click.is(id) {
            self.click.kill();
            self.begin_click();
        } else if self.delay.is(id) {
            self.delay.kill();
            self.begin();
        } else if self.frames.is(id) {
            self.frame(Instant::now());
        }
    }

    /// Reads what the pill shows: the caret, the languages and the theme. None when the pill must stay hidden.
    fn prepare() -> Option<(Shown, usize)> {
        if target::suppressed() {
            return None;
        }
        let caret = target::caret_rect()?;
        let langs = target::languages()?;
        let (work, scale) = overlay::monitor_for(&caret);
        let caret = overlay::line_box(caret, scale);
        let current = langs.current;
        let shown = Shown {
            window: unsafe { GetForegroundWindow() },
            caret,
            work,
            scale,
            labels: langs.labels,
            dark: overlay::dark_theme(),
        };
        Some((shown, current))
    }

    /// Checks that the pill may show, then starts the animation for the switch that is due.
    fn begin(&mut self) {
        let Some((shown, to)) = Self::prepare() else {
            return self.hide();
        };
        let count = shown.labels.len();
        let previous = (to + count - 1) % count;
        let fade_in = !self.visible;
        let from = if self.visible {
            self.drawn
        } else {
            previous as f32
        };
        self.shown = Some(shown);
        self.anim = Some(Anim {
            at: self.switched_at,
            from,
            to: to as f32,
            fade_in,
        });
        self.frame(Instant::now());
    }

    /// Shows the pill for a click at the current language, without a slide. The fade and the hold are those of a switch.
    fn begin_click(&mut self) {
        let Some((shown, current)) = Self::prepare() else {
            return self.hide();
        };
        let now = Instant::now();
        // The timeline starts one delay back, so the fade in begins at once, as it does after a switch.
        let at = now
            .checked_sub(Duration::from_millis(DELAY_MS as u64))
            .unwrap_or(now);
        let to = current as f32;
        let fade_in = !self.visible;
        self.shown = Some(shown);
        self.anim = Some(Anim {
            at,
            from: to,
            to,
            fade_in,
        });
        self.frame(now);
    }

    /// Draws the pill for `now`, or hides it when the timeline is over. During the hold it also
    /// hides the pill when the indicator is suppressed, and animates to a language that changed
    /// without a CapsLock switch.
    fn frame(&mut self, now: Instant) {
        let Some(anim) = self.anim else {
            return;
        };
        let elapsed = now.duration_since(anim.at).as_secs_f32() * 1000.0;
        if elapsed >= HOLD_START_MS && elapsed < HOLD_END_MS {
            if target::suppressed() || self.window_changed() {
                return self.hide();
            }
            if let Some(langs) = target::languages() {
                let current = langs.current as f32;
                if current != anim.to {
                    if let Some(shown) = self.shown.as_mut() {
                        shown.labels = langs.labels;
                    }
                    let at = now
                        .checked_sub(Duration::from_millis(DELAY_MS as u64))
                        .unwrap_or(now);
                    self.anim = Some(Anim {
                        at,
                        from: self.drawn,
                        to: current,
                        fade_in: false,
                    });
                    return self.frame(now);
                }
            }
        }
        match timeline(elapsed, anim.fade_in) {
            Step::Wait => self.frames.set(FRAME_MS),
            Step::Hide => self.hide(),
            Step::Show { progress, opacity } => {
                let highlight = anim.from + (anim.to - anim.from) * progress;
                self.draw(highlight, opacity);
                self.visible = true;
                self.drawn = highlight;
                self.frames.set(next_frame_ms(elapsed));
            }
        }
    }

    /// True when the foreground window is no longer the one the pill was shown for.
    fn window_changed(&self) -> bool {
        let window = unsafe { GetForegroundWindow() };
        self.shown.as_ref().is_some_and(|shown| shown.window != window)
    }

    /// Renders the pill with the highlight at `highlight` and shows it at the caret.
    fn draw(&self, highlight: f32, opacity: u8) {
        let Some(shown) = &self.shown else {
            return;
        };
        let picture = render::render(&shown.labels, highlight, shown.dark, shown.scale);
        let gap = (GAP_DIP * shown.scale).round() as i32;
        let at = overlay::place(&shown.caret, &picture.pill, &shown.work, gap);
        self.overlay.show(&picture, at, opacity);
    }

    fn hide(&mut self) {
        self.overlay.hide();
        self.anim = None;
        self.visible = false;
        self.frames.kill();
    }
}

#[cfg(test)]
mod tests {
    use super::{click_allowed, next_frame_ms, timeline, Step, Timer};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_TIMER};

    fn shown(step: Step) -> (f32, u8) {
        match step {
            Step::Show { progress, opacity } => (progress, opacity),
            other => panic!("expected a shown frame, got {other:?}"),
        }
    }

    #[test]
    fn indicator_timer_recognises_its_own_message_after_rearm() {
        let mut timer = Timer::default();
        timer.set(10_000);
        let first = timer.id;
        timer.set(10);
        assert_eq!(timer.id, first);
        let mut msg: MSG = unsafe { std::mem::zeroed() };
        unsafe {
            GetMessageW(&mut msg, std::ptr::null_mut(), WM_TIMER, WM_TIMER);
        }
        assert!(timer.is(msg.wParam));
        timer.kill();
        assert!(!timer.is(msg.wParam));
    }

    #[test]
    fn indicator_waits_until_delay_ends() {
        assert_eq!(timeline(0.0, true), Step::Wait);
        assert_eq!(timeline(59.0, false), Step::Wait);
    }

    #[test]
    fn indicator_starts_slide_at_its_first_position_after_delay() {
        let (progress, opacity) = shown(timeline(60.0, false));
        assert_eq!(progress, 0.0);
        assert_eq!(opacity, 255);
    }

    #[test]
    fn indicator_slide_is_ease_out_half_way_at_half_the_slide_time() {
        // 80 ms into a 160 ms slide: ease-out gives 1 - 0.5^3 = 0.875.
        let (progress, _) = shown(timeline(140.0, false));
        assert!((progress - 0.875).abs() < 1e-5);
    }

    #[test]
    fn indicator_slide_reaches_target_at_end_of_slide() {
        let (progress, _) = shown(timeline(220.0, false));
        assert!((progress - 1.0).abs() < 1e-6);
    }

    #[test]
    fn indicator_fades_in_only_when_hidden_before() {
        let (_, faded) = shown(timeline(100.0, true));
        assert!((faded as i32 - 128).abs() <= 1);
        let (_, visible) = shown(timeline(100.0, false));
        assert_eq!(visible, 255);
    }

    #[test]
    fn indicator_holds_full_opacity_until_hold_end() {
        let (progress, opacity) = shown(timeline(1199.0, false));
        assert_eq!(progress, 1.0);
        assert_eq!(opacity, 255);
    }

    #[test]
    fn indicator_fades_out_after_hold() {
        // 100 ms into a 200 ms fade out.
        let (progress, opacity) = shown(timeline(1300.0, false));
        assert_eq!(progress, 1.0);
        assert!((opacity as i32 - 128).abs() <= 1);
    }

    #[test]
    fn indicator_hides_when_fade_out_ends() {
        assert_eq!(timeline(1400.0, false), Step::Hide);
    }

    #[test]
    fn indicator_frame_interval_is_15_ms_while_animating_and_fading() {
        assert_eq!(next_frame_ms(60.0), 15);
        assert_eq!(next_frame_ms(219.0), 15);
        assert_eq!(next_frame_ms(1250.0), 15);
    }

    #[test]
    fn indicator_hold_is_rechecked_about_every_100_ms() {
        assert_eq!(next_frame_ms(300.0), 100);
    }

    #[test]
    fn indicator_hold_check_wakes_for_fade_out() {
        assert_eq!(next_frame_ms(1195.0), 5);
    }

    #[test]
    fn indicator_click_allowed_without_any_key_switch() {
        assert!(click_allowed(None));
    }

    #[test]
    fn indicator_click_ignored_within_500_ms_of_key_switch() {
        assert!(!click_allowed(Some(0.0)));
        assert!(!click_allowed(Some(499.0)));
    }

    #[test]
    fn indicator_click_allowed_from_500_ms_after_key_switch() {
        assert!(click_allowed(Some(500.0)));
        assert!(click_allowed(Some(2000.0)));
    }
}
