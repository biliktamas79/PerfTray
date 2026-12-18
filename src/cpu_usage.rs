//! Time-based CPU usage: the share of time in which the logical processors were not idle.
//! This is the value of Task Manager's Details and Performance pages, not the frequency-scaled
//! "CPU Utility" value of its tray icon.

use std::collections::VecDeque;

/// Cumulative processor times from `GetSystemTimes`, in 100-nanosecond ticks, summed over all
/// logical processors. `kernel` includes `idle`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CpuTimes {
    pub idle: u64,
    pub kernel: u64,
    pub user: u64,
}

/// The busy share of an interval in percent, split into kernel-mode and user-mode time.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CpuLoad {
    pub kernel: f64,
    pub user: f64,
}

impl CpuLoad {
    pub fn total(self) -> f64 {
        self.kernel + self.user
    }
}

/// The load of the interval from `previous` to `current`. The total is clamped to 0–100, and the
/// two parts always add up to the total. Returns `None` when the interval is zero or negative.
pub fn compute(previous: CpuTimes, current: CpuTimes) -> Option<CpuLoad> {
    let total = elapsed(previous, current);
    if total <= 0 {
        return None;
    }
    let idle = delta(previous.idle, current.idle);
    let user = delta(previous.user, current.user);
    let busy = (100.0 * (1.0 - idle as f64 / total as f64)).clamp(0.0, 100.0);
    let user = (100.0 * user as f64 / total as f64).clamp(0.0, busy);
    Some(CpuLoad {
        kernel: busy - user,
        user,
    })
}

/// The processor time of the interval, summed over all logical processors.
fn elapsed(previous: CpuTimes, current: CpuTimes) -> i128 {
    delta(previous.kernel, current.kernel) + delta(previous.user, current.user)
}

fn delta(previous: u64, current: u64) -> i128 {
    i128::from(current) - i128::from(previous)
}

/// The CPU load over the last `window` sample intervals, updated at every sample. It keeps the
/// samples of the largest window, so that a new window gives its value at once.
#[derive(Debug)]
pub struct CpuUsage {
    samples: VecDeque<CpuTimes>,
    window: usize,
    largest_window: usize,
    load: CpuLoad,
}

impl CpuUsage {
    /// A usage over `window` sample intervals that can change up to `largest_window` intervals.
    /// With one sample a second, 5 gives a 5-second window.
    pub fn new(window: usize, largest_window: usize) -> Self {
        let largest_window = largest_window.max(window).max(1);
        Self {
            samples: VecDeque::with_capacity(largest_window + 1),
            window: window.clamp(1, largest_window),
            largest_window,
            load: CpuLoad::default(),
        }
    }

    /// Changes the window and returns the load over the new window from the kept samples.
    pub fn set_window(&mut self, window: usize) -> CpuLoad {
        self.window = window.clamp(1, self.largest_window);
        self.refresh_load();
        self.load
    }

    /// Adds a sample and returns the load over the window that ends with it.
    /// Keeps the last value when no time passed or the counters went back. Returns 0 for the first sample.
    pub fn update(&mut self, current: CpuTimes) -> CpuLoad {
        if let Some(&newest) = self.samples.back() {
            let time_passed = elapsed(newest, current);
            if time_passed == 0 {
                return self.load;
            }
            if time_passed < 0 {
                self.samples.clear();
            }
        }
        self.samples.push_back(current);
        if self.samples.len() > self.largest_window + 1 {
            self.samples.pop_front();
        }
        self.refresh_load();
        self.load
    }

    /// Computes the load from the sample `window` intervals before the newest one, or from the
    /// oldest kept sample when there are fewer. Keeps the last value when there is no interval.
    fn refresh_load(&mut self) {
        let Some(&newest) = self.samples.back() else {
            return;
        };
        let oldest = self.samples[self.samples.len().saturating_sub(self.window + 1)];
        if let Some(load) = compute(oldest, newest) {
            self.load = load;
        }
    }
}
