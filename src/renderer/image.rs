
use image::ImageReader;

use super::Color;

#[derive(Debug, Clone)]
pub struct Image {
    width: u32,
    height: u32,
    pixels: Vec<Color>,
}

impl Image {
    pub fn load(path: &str) -> Result<Self, image::ImageError> {
        let decoded = ImageReader::open(path)?
            .decode()?
            .to_rgba8();

        let width = decoded.width();
        let height = decoded.height();

        let pixels = decoded
            .pixels()
            .map(|pixel| {
                Color::new(
                    pixel[0],
                    pixel[1],
                    pixel[2],
                    pixel[3],
                )
            })
            .collect();

        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn pixels(&self) -> &[Color] {
        &self.pixels
    }

    pub fn get_pixel(&self, x: u32, y: u32) -> Option<Color> {
        if x >= self.width || y >= self.height {
            return None;
        }

        let index = y as usize * self.width as usize + x as usize;

        self.pixels.get(index).copied()
    }

    pub fn sample_bilinear(&self, x: f64, y: f64) -> Color {
        if self.width == 0 || self.height == 0 {
            return Color::new(0, 0, 0, 0);
        }

        let x = x.clamp(0.0, (self.width - 1) as f64);
        let y = y.clamp(0.0, (self.height - 1) as f64);

        let x0 = x.floor() as u32;
        let y0 = y.floor() as u32;

        let x1 = (x0 + 1).min(self.width - 1);
        let y1 = (y0 + 1).min(self.height - 1);

        let fx = x - x0 as f64;
        let fy = y - y0 as f64;

        let c00 = self.get_pixel(x0, y0).unwrap();
        let c10 = self.get_pixel(x1, y0).unwrap();
        let c01 = self.get_pixel(x0, y1).unwrap();
        let c11 = self.get_pixel(x1, y1).unwrap();

        let interpolate = |a: u8, b: u8, c: u8, d: u8| -> u8 {
            let top = a as f64 * (1.0 - fx) + b as f64 * fx;
            let bottom = c as f64 * (1.0 - fx) + d as f64 * fx;

            (top * (1.0 - fy) + bottom * fy)
                .round()
                .clamp(0.0, 255.0) as u8
        };

        Color::new(
            interpolate(c00.r, c10.r, c01.r, c11.r),
            interpolate(c00.g, c10.g, c01.g, c11.g),
            interpolate(c00.b, c10.b, c01.b, c11.b),
            interpolate(c00.a, c10.a, c01.a, c11.a),
        )
    }
}
