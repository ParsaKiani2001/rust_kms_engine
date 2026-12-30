use crate::renderer::{
    Canvas,
    Color,
    Font,
    Image,
};

pub struct DesktopBenchmark {
    font: Option<Font>,
    image: Option<Image>,
    frame: u64,
}

impl DesktopBenchmark {
    pub fn new() -> Self {
        let font = Font::load(
            "assets/fonts/Vazir.ttf"
        ).ok();

        let image = Image::load(
            "assets/test.png"
        ).ok();

        println!("Desktop Benchmark initialized");
        println!("Font loaded: {}", font.is_some());
        println!("Image loaded: {}", image.is_some());

        Self {
            font,
            image,
            frame: 0,
        }
    }

    pub fn draw(&mut self, canvas: &mut Canvas) {
        let width = canvas.width() as i32;
        let height = canvas.height() as i32;

        let time = self.frame as f32 * 0.018;

        self.frame += 1;

        canvas.clear(
            Color::new(12, 20, 38, 255)
        );

        // Background gradient
        for y in 0..height {
            let t = y as f32 / height as f32;

            canvas.fill_rect(
                0,
                y,
                width,
                1,
                Color::new(
                    (12.0 + 24.0 * t) as u8,
                    (25.0 + 35.0 * t) as u8,
                    (48.0 + 55.0 * t) as u8,
                    255,
                ),
            );
        }

        // Ten animated windows
        for i in 0..10 {
            let phase = i as f32 * 0.74;

            let w = 340;
            let h = 220;

            let x = (
                (width - w).max(0) as f32
                    * (0.5 + 0.43
                        * (time + phase).sin())
            ) as i32;

            let y = (
                (height - h - 60).max(0) as f32
                    * (0.5 + 0.43
                        * (time * 0.71 + phase).cos())
            ) as i32;

            // Layered shadow
            for spread in (1..=4).rev() {
                let s = spread * 3;

                Self::rounded_panel(
                    canvas,
                    x - s,
                    y - s + 8,
                    w + s * 2,
                    h + s * 2,
                    14 + s,
                    Color::new(0, 0, 0, 14),
                );
            }

            // Translucent window
            Self::rounded_panel(
                canvas,
                x,
                y,
                w,
                h,
                14,
                Color::new(26, 42, 66, 210),
            );

            // Title bar
            canvas.blend_rect(
                x + 12,
                y + 10,
                w - 24,
                32,
                Color::new(115, 155, 210, 65),
            );

            // Window controls
            canvas.fill_circle(
                x + 26,
                y + 26,
                5,
                Color::new(255, 95, 87, 255),
            );

            canvas.fill_circle(
                x + 44,
                y + 26,
                5,
                Color::new(255, 189, 46, 255),
            );

            canvas.fill_circle(
                x + 62,
                y + 26,
                5,
                Color::new(39, 201, 63, 255),
            );

            // Persian text
            if let Some(font) = &self.font {
                canvas.draw_text(
                    font,
                    "موتور گرافیکی",
                    x + 100,
                    y + 12,
                    17.0,
                    Color::WHITE,
                );
            }

            // PNG thumbnail
            if let Some(image) = &self.image {
                canvas.draw_image_scaled(
                    x + 20,
                    y + 57,
                    96,
                    96,
                    image,
                );
            }

            // Content
            for row in 0..4 {
                canvas.blend_rect(
                    x + 135,
                    y + 62 + row * 22,
                    175 - row * 14,
                    9,
                    Color::new(190, 215, 255, 100),
                );
            }

            // Animated progress
            let progress =
                (0.5 + 0.5 * (time + phase).sin())
                    * 290.0;

            canvas.blend_rect(
                x + 20,
                y + 182,
                290,
                10,
                Color::new(100, 130, 170, 90),
            );

            canvas.fill_rect(
                x + 20,
                y + 182,
                progress as i32,
                10,
                Color::new(45, 205, 190, 255),
            );
        }

        // Desktop taskbar
        canvas.blend_rect(
            0,
            height - 52,
            width,
            52,
            Color::new(10, 15, 30, 220),
        );

        for i in 0..8 {
            let x = width / 2 - 200 + i * 50;

            Self::rounded_panel(
                canvas,
                x,
                height - 44,
                36,
                36,
                8,
                Color::new(
                    (45 + i * 20) as u8,
                    145,
                    220,
                    220,
                ),
            );
        }
    }

    fn rounded_panel(
        canvas: &mut Canvas,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        radius: i32,
        color: Color,
    ) {
        let r = radius
            .min(width / 2)
            .min(height / 2)
            .max(0);

        for row in 0..height {
            let dy = if row < r {
                r - row - 1
            } else if row >= height - r {
                row - (height - r)
            } else {
                0
            };

            let inset = if dy > 0 {
                r - ((r * r - dy * dy) as f32)
                    .sqrt() as i32
            } else {
                0
            };

            canvas.blend_span(
                y + row,
                x + inset,
                x + width - inset,
                color,
            );
        }
    }
}