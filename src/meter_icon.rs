//! Turns the meter pixels into a tray icon handle at run time.

use core::ffi::c_void;
use core::mem::size_of;
use core::ptr::null_mut;

use perftray::cpu_usage::CpuLoad;

use crate::meter_pixels::{bevel_width, paint_meter};
use crate::win32::*;

/// One drawn state of the meter. PerfTray makes a new icon only when this state changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    pub size: i32,
    kernel_rows: i32,
    user_rows: i32,
    light_taskbar: bool,
}

impl Frame {
    pub fn new(size: i32, load: CpuLoad, light_taskbar: bool) -> Self {
        let inner_rows = size - 2 * bevel_width(size);
        let rows = |percent: f64| ((percent / 100.0 * f64::from(inner_rows)).round() as i32).clamp(0, inner_rows);
        let busy_rows = rows(load.total());
        let kernel_rows = rows(load.kernel).min(busy_rows);
        Self {
            size,
            kernel_rows,
            user_rows: busy_rows - kernel_rows,
            light_taskbar,
        }
    }

}

/// A 32-bit top-down bitmap and a mask of one size, reused for every frame of that size.
pub struct MeterCanvas {
    size: i32,
    color: HBITMAP,
    pixels: *mut u32,
    mask: HBITMAP,
}

impl MeterCanvas {
    pub fn new(size: i32) -> Option<Self> {
        if size <= 0 {
            return None;
        }
        let header = BITMAPINFOHEADER {
            size: size_of::<BITMAPINFOHEADER>() as u32,
            width: size,
            height: -size,
            planes: 1,
            bit_count: 32,
            compression: BI_RGB,
            size_image: 0,
            x_pels_per_meter: 0,
            y_pels_per_meter: 0,
            colors_used: 0,
            colors_important: 0,
        };
        let mut bits: *mut c_void = null_mut();
        let color = unsafe { CreateDIBSection(null_mut(), &header, DIB_RGB_COLORS, &mut bits, null_mut(), 0) };
        let mut canvas = Self {
            size,
            color,
            pixels: bits.cast(),
            mask: null_mut(),
        };
        let mask_bits = vec![0u8; mask_stride(size) * size as usize];
        canvas.mask = unsafe { CreateBitmap(size, size, 1, 1, mask_bits.as_ptr().cast()) };
        let complete = !canvas.color.is_null() && !canvas.pixels.is_null() && !canvas.mask.is_null();
        complete.then_some(canvas)
    }

    pub fn size(&self) -> i32 {
        self.size
    }

    /// The 32-bit color bitmap that `paint` fills.
    pub fn bitmap(&self) -> HBITMAP {
        self.color
    }

    /// Paints the frame into the color bitmap.
    pub fn paint(&mut self, frame: Frame) {
        let (size, kernel_rows, user_rows, light) = (self.size, frame.kernel_rows, frame.user_rows, frame.light_taskbar);
        paint_meter(self.pixels_mut(), size, kernel_rows, user_rows, light);
    }

    /// Draws the frame and returns a new icon. The caller owns the icon and destroys it with `DestroyIcon`.
    pub fn draw(&mut self, frame: Frame) -> Option<HICON> {
        self.paint(frame);
        let info = ICONINFO {
            is_icon: 1,
            x_hotspot: 0,
            y_hotspot: 0,
            mask: self.mask,
            color: self.color,
        };
        let icon = unsafe { CreateIconIndirect(&info) };
        (!icon.is_null()).then_some(icon)
    }

    fn pixels_mut(&mut self) -> &mut [u32] {
        let count = (self.size * self.size) as usize;
        unsafe { core::slice::from_raw_parts_mut(self.pixels, count) }
    }
}

impl Drop for MeterCanvas {
    fn drop(&mut self) {
        for bitmap in [self.color, self.mask] {
            if !bitmap.is_null() {
                unsafe { DeleteObject(bitmap) };
            }
        }
    }
}

/// Monochrome bitmap rows are aligned to 16 bits.
fn mask_stride(size: i32) -> usize {
    (size as usize).div_ceil(16) * 2
}
