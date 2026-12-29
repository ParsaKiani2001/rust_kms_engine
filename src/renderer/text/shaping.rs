
use rustybuzz::{Face, UnicodeBuffer, Direction};

use super::font::Font;
pub use super::bidi::{split_bidi_runs, TextDirection};

pub struct ShapedGlyph {
    pub id: u32,
    pub cluster: u32,
    pub x_advance: f32,
    pub y_advance: f32,
    pub x_offset: f32,
    pub y_offset: f32,
}

pub struct ShapedText {
    pub glyphs: Vec<ShapedGlyph>,
    pub width: f32,
    pub height: f32,
}

pub fn shape_text(
    font: &Font,
    text: &str,
    size: f32,
    direction: TextDirection,
) -> ShapedText {
    let face = Face::from_slice(font.data(), 0)
        .expect("Invalid font data");

    let scale = size / font.units_per_em() as f32;

    let mut glyphs = Vec::new();
    let mut width = 0.0;

    let runs = if direction == TextDirection::Auto {
        split_bidi_runs(text)
    } else {
        vec![super::bidi::BidiRun {
            range: 0..text.len(),
            direction,
        }]
    };

    for run in runs {
        let run_text = &text[run.range];

        let mut buffer = UnicodeBuffer::new();
        buffer.push_str(run_text);

        let is_rtl = run.direction == TextDirection::RightToLeft;

        buffer.set_direction(
            if is_rtl {
                Direction::RightToLeft
            } else {
                Direction::LeftToRight
            }
        );

        let glyph_buffer = rustybuzz::shape(
            &face,
            &[],
            buffer,
        );

        let infos = glyph_buffer.glyph_infos();
        let positions = glyph_buffer.glyph_positions();

        let mut run_glyphs = Vec::with_capacity(infos.len());

        for (info, position) in infos.iter().zip(positions.iter()) {
            let x_advance = position.x_advance as f32 * scale;
            let y_advance = position.y_advance as f32 * scale;

            run_glyphs.push(ShapedGlyph {
                id: info.glyph_id,
                cluster: info.cluster,
                x_advance: x_advance.abs(),
                y_advance,
                x_offset: position.x_offset as f32 * scale,
                y_offset: position.y_offset as f32 * scale,
            });
        }

        

        for glyph in run_glyphs {
            width += glyph.x_advance;
            glyphs.push(glyph);
        }
    }

    ShapedText {
        glyphs,
        width,
        height: size,
    }
}
