//! The pixels of the meter: a sunken well, like Task Manager's tray icon, filled from the bottom
//! with kernel time and then user time. The app draws the tray icon with it, and build.rs draws
//! the exe icon with it, so the two always look the same.

const WHITE: u32 = 0xFFFF_FFFF;

/// The well is gray with a dot grid on both themes, as in Task Manager's icon. The kernel and user
/// colors are the validated dark-surface pair, which stands out more from the gray well.
const WELL: u32 = 0xFF8C_8C8C;
const WELL_DOT: u32 = 0xFF80_8080;
const KERNEL: u32 = 0xFFE7_6624;
const USER: u32 = 0xFF33_8CED;

/// Colors as 0xAARRGGBB for the sunken edges, which must show on the taskbar around the icon.
struct Palette {
    shadow: u32,
    highlight: u32,
}

const DARK_TASKBAR: Palette = Palette {
    shadow: 0xFF0A_0A0A,
    highlight: 0xFF9A_9A9A,
};

const LIGHT_TASKBAR: Palette = Palette {
    shadow: 0xFF5E_5E5E,
    highlight: WHITE,
};

pub fn bevel_width(size: i32) -> i32 {
    (size / 16).max(1)
}

/// Paints a `size` x `size` top-down image, one 0xAARRGGBB value per pixel.
pub fn paint_meter(pixels: &mut [u32], size: i32, kernel_rows: i32, user_rows: i32, light_taskbar: bool) {
    let bevel = bevel_width(size);
    let inner_width = f64::from(size - 2 * bevel);
    let kernel_top = size - bevel - kernel_rows;
    let user_top = kernel_top - user_rows;
    let grid_step = (size / 9).max(3);
    let palette = if light_taskbar { &LIGHT_TASKBAR } else { &DARK_TASKBAR };
    for (index, pixel) in pixels.iter_mut().enumerate() {
        let (x, y) = (index as i32 % size, index as i32 / size);
        let (to_top_left, to_bottom_right) = (x.min(y), (size - 1 - x).min(size - 1 - y));
        let across = (f64::from(x - bevel) + 0.5) / inner_width;
        let on_grid_dot = (x - bevel) % grid_step == grid_step - 1 && (y - bevel) % grid_step == grid_step - 1;
        *pixel = if to_top_left.min(to_bottom_right) < bevel {
            if to_top_left <= to_bottom_right { palette.shadow } else { palette.highlight }
        } else if y >= kernel_top {
            lit_like_a_cylinder(KERNEL, across)
        } else if y >= user_top {
            lit_like_a_cylinder(USER, across)
        } else if on_grid_dot {
            WELL_DOT
        } else {
            WELL
        };
    }
}

/// Brightest at a third of the bar width, the base color at the right edge. `across` is 0 to 1.
fn lit_like_a_cylinder(color: u32, across: f64) -> u32 {
    let lift = 0.30 * (1.0 - ((across - 0.3) / 0.7).powi(2)).max(0.0);
    mix(color, WHITE, lift)
}

fn mix(color: u32, toward: u32, amount: f64) -> u32 {
    let channel = |shift: u32| {
        let (from, to) = (f64::from((color >> shift) & 0xFF), f64::from((toward >> shift) & 0xFF));
        ((from + (to - from) * amount).round() as u32) << shift
    };
    0xFF00_0000 | channel(16) | channel(8) | channel(0)
}
