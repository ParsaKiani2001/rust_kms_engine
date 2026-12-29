
use super::font::Font;
use super::font_collection::FontCollection;
use super::shaping::{
    shape_text,
    shape_text_with_collection,
    ShapedText,
    TextDirection,
};
pub struct TextLayout {
    pub lines: Vec<ShapedText>,
    pub width: f32,
    pub height: f32,
    pub line_height: f32,
}

pub fn layout_text(
    font: &Font,
    text: &str,
    size: f32,
    max_width: Option<f32>,
) -> TextLayout {
    let line_height = size * 1.4;

    let mut lines = Vec::new();
    let mut current_line = String::new();

    for word in text.split_whitespace() {
        let candidate = if current_line.is_empty() {
            word.to_string()
        } else {
            format!("{} {}", current_line, word)
        };

        let shaped = shape_text(
            font,
            &candidate,
            size,
            TextDirection::Auto,
        );

        if let Some(limit) = max_width {
            if shaped.width > limit && !current_line.is_empty() {
                lines.push(shape_text(
                    font,
                    &current_line,
                    size,
                    TextDirection::Auto,
                ));

                current_line = word.to_string();
                continue;
            }
        }

        current_line = candidate;
    }

    if !current_line.is_empty() {
        lines.push(shape_text(
            font,
            &current_line,
            size,
            TextDirection::Auto,
        ));
    }

    let width = lines
        .iter()
        .map(|line| line.width)
        .fold(0.0_f32, f32::max);

    let height = lines.len() as f32 * line_height;

    TextLayout {
        lines,
        width,
        height,
        line_height,
    }
}

pub fn layout_text_with_collection(
    fonts: &FontCollection,
    text: &str,
    size: f32,
    max_width: Option<f32>,
) -> TextLayout {
    let line_height = size * 1.4;
    let mut lines = Vec::new();
    let mut current_line = String::new();

    for word in text.split_whitespace() {
        let candidate = if current_line.is_empty() {
            word.to_string()
        } else {
            format!("{} {}", current_line, word)
        };

        let shaped = shape_text_with_collection(
            fonts,
            &candidate,
            size,
            TextDirection::Auto,
        );

        if let Some(limit) = max_width {
            if shaped.width > limit && !current_line.is_empty() {
                lines.push(shape_text_with_collection(
                    fonts,
                    &current_line,
                    size,
                    TextDirection::Auto,
                ));

                current_line = word.to_string();
                continue;
            }
        }

        current_line = candidate;
    }

    if !current_line.is_empty() {
        lines.push(shape_text_with_collection(
            fonts,
            &current_line,
            size,
            TextDirection::Auto,
        ));
    }

    let width = lines
        .iter()
        .map(|line| line.width)
        .fold(0.0_f32, f32::max);

    let height = lines.len() as f32 * line_height;

    TextLayout {
        lines,
        width,
        height,
        line_height,
    }
}