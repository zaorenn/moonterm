//! MoonTerm: frames on demand.
//!
//! The original invalidates every window at every vblank, so a window in which nothing changes
//! still wakes the program 60 to 240 times a second: 4 to 5 % of a core for a terminal nobody
//! touches, measured at 180 Hz. GPUI's core tells a platform when a window has something to draw
//! (`PlatformWindow::frame_waker` and `schedule_frame`); here Windows listens to it. The clock
//! thread sleeps until a window asks, and paces the frames of a running animation by the vblank.

use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use windows::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{IsIconic, IsWindowVisible},
};

/// How long the clock sleeps at most. It then looks for a lost graphics device and invalidates the
/// windows once, so a frame nobody asked for is late and not missing.
pub(crate) const TICK: Duration = Duration::from_millis(500);

pub(crate) struct Demand {
    wanted: Mutex<bool>,
    changed: Condvar,
}

/// One for the program: its windows share the clock thread.
pub(crate) static FRAMES: Demand = Demand::new();

impl Demand {
    const fn new() -> Self {
        // the first window has not been drawn yet
        Self { wanted: Mutex::new(true), changed: Condvar::new() }
    }

    fn wanted(&self) -> MutexGuard<'_, bool> {
        self.wanted.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Something has to be drawn. Any thread may ask.
    pub(crate) fn request(&self) {
        let mut wanted = self.wanted();
        if !*wanted {
            *wanted = true;
            self.changed.notify_all();
        }
    }

    /// This window has something to draw. A hidden or minimized one gets no `WM_PAINT` and would
    /// ask for ever; it is drawn when it is shown or restored.
    pub(crate) fn request_for(&self, window: HWND) {
        if unsafe { IsWindowVisible(window).as_bool() && !IsIconic(window).as_bool() } {
            self.request();
        }
    }

    /// Sleeps until a frame is asked for, `timeout` at most.
    pub(crate) fn wait(&self, timeout: Duration) {
        let wanted = self.wanted();
        drop(
            self.changed
                .wait_timeout_while(wanted, timeout, |wanted| !*wanted)
                .unwrap_or_else(PoisonError::into_inner),
        );
    }

    /// The windows are about to be invalidated: what was asked for until now is answered.
    pub(crate) fn answer(&self) {
        *self.wanted() = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn a_clock_nobody_asks_sleeps_for_its_whole_tick() {
        let d = Demand::new();
        d.answer();
        let t = Instant::now();
        d.wait(Duration::from_millis(60));
        assert!(t.elapsed() >= Duration::from_millis(55));
    }

    #[test]
    fn a_request_wakes_it_and_one_that_came_first_is_not_lost() {
        static D: Demand = Demand::new();
        D.answer();
        let asks = std::thread::spawn(|| {
            std::thread::sleep(Duration::from_millis(30));
            D.request();
        });
        let t = Instant::now();
        D.wait(Duration::from_secs(20));
        assert!(t.elapsed() < Duration::from_secs(10));
        asks.join().unwrap();
        // not answered yet: the next wait returns at once
        let t = Instant::now();
        D.wait(Duration::from_secs(20));
        assert!(t.elapsed() < Duration::from_secs(10));
    }
}
