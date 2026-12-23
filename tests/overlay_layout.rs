use perftray::overlay_layout::{Bounds, overlay_bounds};

/// The second screen of the author's desk: 2944 x 1840 at 225%, with a 108-pixel taskbar.
/// Its clock starts at x = 2972.
const MONITOR: Bounds = Bounds { left: 203, top: 1440, right: 3147, bottom: 3280 };
const TASKBAR: Bounds = Bounds { left: 203, top: 3172, right: 3147, bottom: 3280 };
const TOP_TASKBAR: Bounds = Bounds { left: 203, top: 1440, right: 3147, bottom: 1548 };
const LEFT_TASKBAR: Bounds = Bounds { left: 203, top: 1440, right: 311, bottom: 3280 };
const RIGHT_TASKBAR: Bounds = Bounds { left: 3039, top: 1440, right: 3147, bottom: 3280 };
const SIZE: i32 = 36;
/// The default offset of 12 pixels at 96 DPI, at 225%.
const LEFT_END: i32 = 27;

fn moved_down(bounds: Bounds, pixels: i32) -> Bounds {
    Bounds { top: bounds.top + pixels, bottom: bounds.bottom + pixels, ..bounds }
}

#[test]
fn sits_at_the_left_end_in_the_middle_of_the_taskbar() {
    let expected = Bounds { left: 230, top: 3208, right: 266, bottom: 3244 };
    assert_eq!(overlay_bounds(TASKBAR, MONITOR, SIZE, LEFT_END), Some(expected));
}

#[test]
fn a_negative_offset_counts_from_the_right_end() {
    let before_the_clock = -90 * 216 / 96;
    let expected = Bounds { left: 2909, top: 3208, right: 2945, bottom: 3244 };
    assert_eq!(overlay_bounds(TASKBAR, MONITOR, SIZE, before_the_clock), Some(expected));
}

#[test]
fn a_too_large_offset_keeps_the_square_on_the_taskbar() {
    assert_eq!(overlay_bounds(TASKBAR, MONITOR, SIZE, 5000).map(|slot| slot.right), Some(3147));
    assert_eq!(overlay_bounds(TASKBAR, MONITOR, SIZE, -5000).map(|slot| slot.left), Some(203));
}

#[test]
fn follows_the_taskbar_while_it_slides() {
    let slot = overlay_bounds(moved_down(TASKBAR, 30), MONITOR, SIZE, LEFT_END);
    assert_eq!(slot.map(|slot| slot.top), Some(3238));
}

#[test]
fn hides_when_the_taskbar_slides_off_the_monitor() {
    assert_eq!(overlay_bounds(moved_down(TASKBAR, 106), MONITOR, SIZE, LEFT_END), None);
}

#[test]
fn a_top_taskbar_has_the_meter_in_the_middle_of_the_bar() {
    let expected = Bounds { left: 230, top: 1476, right: 266, bottom: 1512 };
    assert_eq!(overlay_bounds(TOP_TASKBAR, MONITOR, SIZE, LEFT_END), Some(expected));
}

#[test]
fn a_side_taskbar_has_the_meter_at_the_top_end_in_the_middle_of_the_bar() {
    let expected = Bounds { left: 239, top: 1467, right: 275, bottom: 1503 };
    assert_eq!(overlay_bounds(LEFT_TASKBAR, MONITOR, SIZE, LEFT_END), Some(expected));
}

#[test]
fn a_negative_offset_counts_from_the_bottom_end_of_a_side_taskbar() {
    let expected = Bounds { left: 3075, top: 3042, right: 3111, bottom: 3078 };
    assert_eq!(overlay_bounds(RIGHT_TASKBAR, MONITOR, SIZE, -202), Some(expected));
}
