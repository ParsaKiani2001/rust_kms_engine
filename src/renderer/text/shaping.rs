use rustybuzz::{Face, UnicodeBuffer, Direction};
use unicode_segmentation::UnicodeSegmentation;
use super::font::Font;
use super::font_collection::FontCollection;
pub use super::bidi::{split_bidi_runs, TextDirection};

pub struct ShapedGlyph {
    pub id: u32,
    pub cluster: u32,
    pub font_index: usize,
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
                font_index: 0,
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
pub fn shape_text_with_collection(
    fonts: &FontCollection,
    text: &str,
    size: f32,
    direction: TextDirection,
) -> ShapedText {
    let Some(primary_index) = fonts.primary_index() else {
        return ShapedText {
            glyphs: Vec::new(),
            width: 0.0,
            height: size,
        };
    };

    let runs = if direction == TextDirection::Auto {
        split_bidi_runs(text)
    } else {
        vec![super::bidi::BidiRun {
            range: 0..text.len(),
            direction,
        }]
    };

    let mut glyphs = Vec::new();
    let mut total_width = 0.0;

    for bidi_run in runs {
        let run_text = &text[bidi_run.range.clone()];

        // تقسیم متن به Grapheme Cluster و انتخاب فونت
        let mut segments: Vec<(usize, usize, usize)> = Vec::new();

        for (start, grapheme) in run_text.grapheme_indices(true) {
            let end = start + grapheme.len();

            let font_index = fonts
                .fonts
                .iter()
                .position(|font| {
                    grapheme.chars().all(|character| {
                        character.is_control()
                            || character == '\u{200D}'
                            || (character >= '\u{FE00}'
                                && character <= '\u{FE0F}')
                            || font.supports_character(character)
                    })
                })
                .unwrap_or(primary_index);

            if let Some(last) = segments.last_mut() {
                if last.2 == font_index && last.1 == start {
                    last.1 = end;
                    continue;
                }
            }

            segments.push((start, end, font_index));
        }

        // در متن RTL ترتیب Runهای فونت باید معکوس شود.
        if bidi_run.direction == TextDirection::RightToLeft {
            segments.reverse();
        }

        for (start, end, font_index) in segments {
            let Some(font) = fonts.font_at(font_index) else {
                continue;
            };

            let segment_text = &run_text[start..end];

            let Some(face) = Face::from_slice(font.data(), 0) else {
                continue;
            };

            let scale = size / font.units_per_em() as f32;

            let mut buffer = UnicodeBuffer::new();
            buffer.push_str(segment_text);

            buffer.set_direction(
                match bidi_run.direction {
                    TextDirection::RightToLeft => Direction::RightToLeft,
                    _ => Direction::LeftToRight,
                },
            );

            let shaped = rustybuzz::shape(&face, &[], buffer);

            for (info, position) in shaped
                .glyph_infos()
                .iter()
                .zip(shaped.glyph_positions())
            {
                let x_advance = position.x_advance as f32 * scale;
                let y_advance = position.y_advance as f32 * scale;

                let glyph = ShapedGlyph {
                    id: info.glyph_id,
                    cluster: info.cluster
                        + bidi_run.range.start as u32
                        + start as u32,
                    font_index,
                    x_advance: x_advance.abs(),
                    y_advance,
                    x_offset: position.x_offset as f32 * scale,
                    y_offset: position.y_offset as f32 * scale,
                };

                total_width += glyph.x_advance;
                glyphs.push(glyph);
            }
        }
    }

    ShapedText {
        glyphs,
        width: total_width,
        height: size,
    }
}