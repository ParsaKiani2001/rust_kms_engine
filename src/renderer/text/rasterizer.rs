
use super::font::Font;
use super::shaping::ShapedText;
use super::font_collection::FontCollection;
use crate::renderer::text::shape_text_with_collection;
use super::super::{Canvas, Color};

pub fn draw_shaped_text(
    canvas: &mut Canvas,
    font: &Font,
    text: &ShapedText,
    x: f32,
    baseline_y: f32,
    size: f32,
    color: Color,
) {
    let mut pen_x = x;
    let mut pen_y = baseline_y;

    for glyph in &text.glyphs {
        let (metrics, bitmap) = font
            .rasterizer()
            .rasterize_indexed(glyph.id as u16, size);

        let glyph_x = pen_x
            + glyph.x_offset
            + metrics.xmin as f32;

        let glyph_y = pen_y
            - glyph.y_offset
            - metrics.ymin as f32
            - metrics.height as f32;

        for row in 0..metrics.height {
            for column in 0..metrics.width {
                let index = row * metrics.width + column;
                let coverage = bitmap[index];

                if coverage == 0 {
                    continue;
                }

                let alpha = (
                    coverage as u16 * color.a as u16 / 255
                ) as u8;

                let pixel_color = Color::new(
                    color.r,
                    color.g,
                    color.b,
                    alpha,
                );

                let px = glyph_x + column as f32;
                let py = glyph_y + row as f32;

                if px >= 0.0 && py >= 0.0 {
                    canvas.blend_pixel(
                        px.round() as i32,
                        py.round() as i32,
                        pixel_color,
                    );
                }
            }
        }

        pen_x += glyph.x_advance;
        pen_y -= glyph.y_advance;
    }
}

pub fn draw_shaped_text_with_collection(
    canvas: &mut Canvas,
    fonts: &FontCollection,
    text: &ShapedText,
    x: f32,
    baseline_y: f32,
    size: f32,
    color: Color,
) {
    let mut pen_x = x;
    let mut pen_y = baseline_y;

    for glyph in &text.glyphs {
        let Some(font) = fonts.font_at(glyph.font_index) else {
            pen_x += glyph.x_advance;
            pen_y -= glyph.y_advance;
            continue;
        };

        let (metrics, bitmap) = font
            .rasterizer()
            .rasterize_indexed(glyph.id as u16, size);

        let glyph_x = pen_x
            + glyph.x_offset
            + metrics.xmin as f32;

        let glyph_y = pen_y
            - glyph.y_offset
            - metrics.ymin as f32
            - metrics.height as f32;

        for row in 0..metrics.height {
            for column in 0..metrics.width {
                let index = row * metrics.width + column;
                let coverage = bitmap[index];

                if coverage == 0 {
                    continue;
                }

                let alpha = (
                    coverage as u16 * color.a as u16 / 255
                ) as u8;

                let pixel_color = Color::new(
                    color.r,
                    color.g,
                    color.b,
                    alpha,
                );

                let px = glyph_x + column as f32;
                let py = glyph_y + row as f32;

                if px >= 0.0 && py >= 0.0 {
                    canvas.blend_pixel(
                        px.round() as i32,
                        py.round() as i32,
                        pixel_color,
                    );
                }
            }
        }

        pen_x += glyph.x_advance;
        pen_y -= glyph.y_advance;
    }
}