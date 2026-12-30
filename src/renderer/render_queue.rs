use super::canvas::Canvas;
use super::color::Color;

#[derive(Clone, Copy)]
struct RectCommand {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    color: Color,
}

pub struct RenderQueue {
    row_coverage: Vec<usize>,
    rects: Vec<RectCommand>,
    coverage: Vec<u64>,
    visible: Vec<usize>,
    width: usize,
    height: usize,
    words_per_row: usize,
}

impl RenderQueue {
    pub fn new(width: u32, height: u32) -> Self {
        let width = width as usize;
        let height = height as usize;

        let words_per_row = width.div_ceil(64);

        Self {
            row_coverage: vec![0; height],
            rects: Vec::with_capacity(10_000),
            coverage: vec![0; words_per_row * height],
            visible: Vec::with_capacity(10_000),
            width,
            height,
            words_per_row,
        }
    }

    #[inline]
    pub fn fill_rect(
        &mut self,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        color: Color,
    ) {
        if width <= 0 || height <= 0 {
            return;
        }

        self.rects.push(RectCommand {
            x,
            y,
            width,
            height,
            color,
        });
    }

    pub fn flush(&mut self, canvas: &mut Canvas) -> usize {
        assert_eq!(canvas.width() as usize, self.width);
        assert_eq!(canvas.height() as usize, self.height);

        self.coverage.fill(0);
        self.row_coverage.fill(0);
        self.visible.clear();

        let mut covered_pixels = 0usize;

        for index in (0..self.rects.len()).rev() {
            if covered_pixels == self.width * self.height {
                break;
            }

            let rect = self.rects[index];

            let left = (rect.x as i64)
                .clamp(0, self.width as i64) as usize;

            let top = (rect.y as i64)
                .clamp(0, self.height as i64) as usize;

            let right = (rect.x as i64 + rect.width as i64)
                .clamp(0, self.width as i64) as usize;

            let bottom = (rect.y as i64 + rect.height as i64)
                .clamp(0, self.height as i64) as usize;

            if left >= right || top >= bottom {
                continue;
            }

            let first_word = left / 64;
            let last_word = (right - 1) / 64;

            let mut visible = false;

            for y in top..bottom {

    if self.row_coverage[y] == self.width {
        continue;
    }

    let row = y * self.words_per_row;

                for word in first_word..=last_word {
                    let start = word * 64;

                    let lo = left.saturating_sub(start);
                    let hi = (right - start).min(64);

                    let mask = (u64::MAX << lo)
                        & (u64::MAX >> (64 - hi));

                    let coverage =
                        &mut self.coverage[row + word];

                    let uncovered = mask & !*coverage;

                    if uncovered != 0 {
                        visible = true;

                        if rect.color.a == 255 {
                            *coverage |= mask;

                            let count = uncovered.count_ones() as usize;

covered_pixels += count;
self.row_coverage[y] += count;
                        }
                    }
                }
            }

            if visible {
                self.visible.push(index);
            }
        }

        // Preserve original drawing order
        for &index in self.visible.iter().rev() {
            let rect = self.rects[index];

            canvas.fill_rect(
                rect.x,
                rect.y,
                rect.width,
                rect.height,
                rect.color,
            );
        }

        let skipped = self.rects.len() - self.visible.len();

        self.rects.clear();

        skipped
    }
}