//! Where the meter overlay goes on a second taskbar. It has no Windows calls, so that `cargo test`
//! can check it.

/// A screen rectangle in physical pixels, as `GetWindowRect` gives it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bounds {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Bounds {
    fn contains(self, other: Bounds) -> bool {
        other.left >= self.left && other.top >= self.top && other.right <= self.right && other.bottom <= self.bottom
    }

    /// True for a taskbar at the left or right edge of the screen.
    fn is_vertical(self) -> bool {
        self.bottom - self.top > self.right - self.left
    }
}

/// The square of `size` pixels on `taskbar`, in the middle across the bar. Along the bar, an
/// `offset` of 0 or more is the space from the left end, or from the top end of a vertical
/// taskbar. A negative one is the space from the right end, or from the bottom end. The square
/// stays on the taskbar. None when the square is not fully on `monitor`, for example while the
/// taskbar hides.
pub fn overlay_bounds(taskbar: Bounds, monitor: Bounds, size: i32, offset: i32) -> Option<Bounds> {
    let (left, top) = if taskbar.is_vertical() {
        (centered(taskbar.left, taskbar.right, size), along(taskbar.top, taskbar.bottom, size, offset))
    } else {
        (along(taskbar.left, taskbar.right, size, offset), centered(taskbar.top, taskbar.bottom, size))
    };
    let slot = Bounds { left, top, right: left + size, bottom: top + size };
    monitor.contains(slot).then_some(slot)
}

/// Where the square starts on the axis from `start` to `end`: `offset` after `start`, or for a
/// negative `offset`, that far before `end`. The square stays between the two.
fn along(start: i32, end: i32, size: i32, offset: i32) -> i32 {
    let wanted = if offset >= 0 { start + offset } else { end + offset - size };
    wanted.clamp(start, (end - size).max(start))
}

fn centered(start: i32, end: i32, size: i32) -> i32 {
    start + (end - start - size) / 2
}
