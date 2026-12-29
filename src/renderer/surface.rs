
use super::{Canvas, Color};

pub struct Surface {
    canvas: Canvas,
    x: i32,
    y: i32,
    opacity: u8,
}

impl Surface {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            canvas: Canvas::new(width, height),
            x: 0,
            y: 0,
            opacity: 255,
        }
    }

    pub fn canvas(&self) -> &Canvas {
        &self.canvas
    }

    pub fn canvas_mut(&mut self) -> &mut Canvas {
        &mut self.canvas
    }

    pub fn set_position(&mut self, x: i32, y: i32) {
        self.x = x;
        self.y = y;
    }

    pub fn position(&self) -> (i32, i32) {
        (self.x, self.y)
    }

    pub fn set_opacity(&mut self, opacity: u8) {
        self.opacity = opacity;
    }

    pub fn opacity(&self) -> u8 {
        self.opacity
    }

    pub fn clear(&mut self, color: Color) {
        self.canvas.clear(color);
    }

    pub fn composite_onto(&self, destination: &mut Canvas) {
        let source_pixels = self.canvas.pixels();

        for sy in 0..self.canvas.height() {
            for sx in 0..self.canvas.width() {
                let dx = self.x as i64 + sx as i64;
                let dy = self.y as i64 + sy as i64;

                if dx < 0
                    || dy < 0
                    || dx >= destination.width() as i64
                    || dy >= destination.height() as i64
                {
                    continue;
                }

                let index =
                    sy as usize * self.canvas.width() as usize
                    + sx as usize;

                let source = source_pixels[index];

                let effective_alpha =
                    (source.a as u16 * self.opacity as u16 / 255) as u8;

                if effective_alpha == 0 {
                    continue;
                }

                destination.blend_pixel(
                    dx as i32,
                    dy as i32,
                    Color::new(
                        source.r,
                        source.g,
                        source.b,
                        effective_alpha,
                    ),
                );
            }
        }
    }
}
