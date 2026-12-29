
use std::ops::Range;
use unicode_bidi::BidiInfo;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextDirection {
    LeftToRight,
    RightToLeft,
    Auto,
}

#[derive(Debug, Clone)]
pub struct BidiRun {
    pub range: Range<usize>,
    pub direction: TextDirection,
}

pub fn split_bidi_runs(text: &str) -> Vec<BidiRun> {
    let bidi = BidiInfo::new(text, None);

    let mut result = Vec::new();

    for paragraph in &bidi.paragraphs {
        let line = paragraph.range.clone();

        let (_, visual_runs) = bidi.visual_runs(
            paragraph,
            line,
        );

        for range in visual_runs {
            if range.is_empty() {
                continue;
            }

            let level = bidi.levels[range.start];

            let direction = if level.is_rtl() {
                TextDirection::RightToLeft
            } else {
                TextDirection::LeftToRight
            };

            result.push(BidiRun {
                range,
                direction,
            });
        }
    }

    result
}
