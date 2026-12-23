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
}

/// The square of `size` pixels on `taskbar`, in the middle from top to bottom. An `offset` of 0 or
/// more is the space from the left edge of the taskbar, and a negative one the space from its right
/// edge. The square stays on the taskbar. None when the square is not fully on `monitor`, for
/// example while the taskbar hides.
pub fn overlay_bounds(taskbar: Bounds, monitor: Bounds, size: i32, offset: i32) -> Option<Bounds> {
    let wanted = if offset >= 0 { taskbar.left + offset } else { taskbar.right + offset - size };
    let left = wanted.clamp(taskbar.left, (taskbar.right - size).max(taskbar.left));
    let top = taskbar.top + (taskbar.bottom - taskbar.top - size) / 2;
    let slot = Bounds { left, top, right: left + size, bottom: top + size };
    monitor.contains(slot).then_some(slot)
}
