//! wangui — a small cross-platform native UI and framebuffer library for Wang.
//!
//! The design follows mygo's useful core: the view is a function called every
//! frame, widgets are immediate-mode, and persistent state lives in the caller,
//! never in the widget tree. This first version renders into a 32-bit RGBA
//! framebuffer and presents it through `minifb` on Windows, macOS, Linux X11 and
//! Wayland. A wgpu backend can replace the presenter without changing the API.

use std::thread;
use std::time::Duration;

use font8x8::{UnicodeFonts, BASIC_FONTS};
use minifb::{Key, MouseButton, MouseMode, Window, WindowOptions};

pub const BG: u32 = 0x0010_1418;
pub const PANEL: u32 = 0x001c_2228;
pub const TEXT: u32 = 0x00e6_edf3;
pub const MUTED: u32 = 0x008b_98a5;
pub const ACCENT: u32 = 0x004f_8cff;
pub const ACCENT_HOVER: u32 = 0x006f_a3ff;
pub const SUCCESS: u32 = 0x003d_cc84;
pub const DANGER: u32 = 0x00ff_5d5d;

/// A frame-local UI context. Widgets draw immediately into the framebuffer.
pub struct Ui {
    width: usize,
    height: usize,
    buffer: Vec<u32>,
    mouse: (f32, f32),
    mouse_down: bool,
    prev_mouse_down: bool,
}

impl Ui {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            buffer: vec![BG; width * height],
            mouse: (0.0, 0.0),
            mouse_down: false,
            prev_mouse_down: false,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn buffer(&self) -> &[u32] {
        &self.buffer
    }

    fn begin_frame(&mut self, mouse: (f32, f32), down: bool) {
        self.mouse = mouse;
        self.prev_mouse_down = self.mouse_down;
        self.mouse_down = down;
    }

    fn end_frame(&mut self) {
        // `prev_mouse_down` is advanced at the next begin_frame; nothing to do.
    }

    pub fn clear(&mut self, color: u32) {
        self.buffer.fill(color & 0x00ff_ffff);
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        if w <= 0 || h <= 0 {
            return;
        }
        let x0 = x.max(0).min(self.width as i32) as usize;
        let y0 = y.max(0).min(self.height as i32) as usize;
        let x1 = (x + w).max(0).min(self.width as i32) as usize;
        let y1 = (y + h).max(0).min(self.height as i32) as usize;
        let color = color & 0x00ff_ffff;
        for row in y0..y1 {
            let start = row * self.width + x0;
            let end = row * self.width + x1;
            self.buffer[start..end].fill(color);
        }
    }

    pub fn text(&mut self, x: i32, y: i32, text: &str, color: u32) {
        self.text_scaled(x, y, text, color, 2);
    }

    pub fn text_scaled(&mut self, x: i32, y: i32, text: &str, color: u32, scale: i32) {
        if scale <= 0 {
            return;
        }
        let mut cursor_x = x;
        for ch in text.chars() {
            if ch == '\n' {
                continue;
            }
            if let Some(glyph) = BASIC_FONTS.get(ch) {
                for (row, bits) in glyph.iter().enumerate() {
                    for col in 0..8 {
                        if bits & (1 << col) != 0 {
                            self.rect(
                                cursor_x + col * scale,
                                y + row as i32 * scale,
                                scale,
                                scale,
                                color,
                            );
                        }
                    }
                }
            }
            cursor_x += 8 * scale;
        }
    }

    pub fn text_width(text: &str, scale: i32) -> i32 {
        text.chars().count() as i32 * 8 * scale.max(1)
    }

    /// Draw a button and return true on the transition from up to down inside it.
    pub fn button(&mut self, x: i32, y: i32, w: i32, h: i32, label: &str) -> bool {
        let (mx, my) = self.mouse;
        let hover = mx >= x as f32
            && mx < (x + w) as f32
            && my >= y as f32
            && my < (y + h) as f32;
        let clicked = hover && self.mouse_down && !self.prev_mouse_down;
        let fill = if hover { ACCENT_HOVER } else { ACCENT };
        self.rect(x, y, w, h, fill);
        let scale = 2;
        let tw = Self::text_width(label, scale);
        self.text_scaled(
            x + (w - tw) / 2,
            y + (h - 8 * scale) / 2,
            label,
            TEXT,
            scale,
        );
        clicked
    }

    pub fn label(&mut self, x: i32, y: i32, text: &str) {
        self.text(x, y, text, TEXT);
    }

    pub fn muted(&mut self, x: i32, y: i32, text: &str) {
        self.text(x, y, text, MUTED);
    }

    /// A vertical stack helper. Persistent state stays in the caller.
    pub fn column(&mut self, x: i32, y: i32, width: i32) -> Stack<'_> {
        Stack {
            ui: self,
            x,
            y,
            width,
            gap: 10,
        }
    }
}

pub struct Stack<'a> {
    ui: &'a mut Ui,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub gap: i32,
}

impl<'a> Stack<'a> {
    pub fn text(&mut self, text: &str) {
        self.ui.text(self.x, self.y, text, TEXT);
        self.y += 16 + self.gap;
    }

    pub fn muted(&mut self, text: &str) {
        self.ui.text(self.x, self.y, text, MUTED);
        self.y += 16 + self.gap;
    }

    pub fn button(&mut self, label: &str) -> bool {
        let w = self.width.min(200).max(80);
        let clicked = self.ui.button(self.x, self.y, w, 36, label);
        self.y += 36 + self.gap;
        clicked
    }

    pub fn gap(&mut self, px: i32) {
        self.y += px;
    }
}

/// Run a native window. The view closure is called once per frame.
pub fn run<F>(title: &str, width: usize, height: usize, mut view: F) -> Result<(), minifb::Error>
where
    F: FnMut(&mut Ui),
{
    let mut window = Window::new(
        title,
        width,
        height,
        WindowOptions {
            resize: true,
            ..WindowOptions::default()
        },
    )?;
    let mut ui = Ui::new(width, height);
    while window.is_open() && !window.is_key_down(Key::Escape) {
        let mouse = window.get_mouse_pos(MouseMode::Clamp).unwrap_or((0.0, 0.0));
        let down = window.get_mouse_down(MouseButton::Left);
        ui.begin_frame(mouse, down);
        ui.clear(BG);
        view(&mut ui);
        ui.end_frame();
        window.update_with_buffer(ui.buffer(), ui.width(), ui.height())?;
        thread::sleep(Duration::from_millis(16));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_width_scales_with_glyphs() {
        assert_eq!(Ui::text_width("abc", 2), 48);
        assert_eq!(Ui::text_width("", 2), 0);
    }

    #[test]
    fn rect_clamps_out_of_bounds_without_panicking() {
        let mut ui = Ui::new(10, 10);
        ui.rect(-5, -5, 100, 100, 0x00ff_0000);
        assert_eq!(ui.buffer()[0], 0x00ff_0000);
        ui.rect(20, 20, 5, 5, 0x0000_ff00);
        // nothing to assert beyond not panicking and not growing the buffer
        assert_eq!(ui.buffer().len(), 100);
    }

    #[test]
    fn button_click_is_edge_triggered() {
        let mut ui = Ui::new(100, 100);
        ui.begin_frame((10.0, 10.0), false);
        assert!(!ui.button(0, 0, 50, 30, "ok"));
        ui.begin_frame((10.0, 10.0), true);
        assert!(ui.button(0, 0, 50, 30, "ok"));
        ui.begin_frame((10.0, 10.0), true);
        assert!(!ui.button(0, 0, 50, 30, "ok"), "held mouse must not re-click");
    }
}
