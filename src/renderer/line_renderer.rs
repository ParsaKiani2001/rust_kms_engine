use super::color::Color;
use rayon::{ThreadPool, ThreadPoolBuilder};
use rayon::prelude::*;
use super::pipeline::RenderScheduler;
use super::simd::SimdFill;

#[derive(Clone, Copy)]
pub struct LineCommand {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
    pub color: Color,
}

pub struct LineRenderer {
     commands: Vec<LineCommand>,
     scheduler: RenderScheduler,
}

impl LineRenderer {
    pub fn new(width: u32, height: u32) -> Self {
    Self {
        commands: Vec::with_capacity(15_000),

        scheduler: RenderScheduler::new(
            width as usize,
            height as usize,
        )
        .expect("Failed to initialize renderer"),
    }
}

    #[inline]
    pub fn draw_line(
        &mut self,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        color: Color,
    ) {
        self.commands.push(LineCommand {
            x0,
            y0,
            x1,
            y1,
            color,
        });
    }

    pub(crate) fn render(
    &mut self,
    pixels: &mut [Color],
    width: usize,
    height: usize,
) {
    if self.commands.is_empty() {
        return;
    }

    if width == 0 || height == 0 {
        self.commands.clear();
        return;
    }

    let workers = self.scheduler.worker_count();

    let rows_per_band = height.div_ceil(workers);
    let chunk_size = rows_per_band * width;

    let commands = &self.commands;

    self.scheduler.execute(|| {
        pixels
            .par_chunks_mut(chunk_size)
            .enumerate()
            .for_each(|(index, band)| {
                let start_y = index * rows_per_band;

                let end_y =
                    (start_y + rows_per_band).min(height);

                render_band(
                    band,
                    width,
                    start_y,
                    end_y,
                    commands,
                );
            });
    });

    self.commands.clear();
}
    pub(crate) fn commands(&self) -> &[LineCommand] {
        &self.commands
    }

    pub(crate) fn clear(&mut self) {
        self.commands.clear();
    }
}

fn render_band(
    pixels: &mut [Color],
    width: usize,
    start_y: usize,
    end_y: usize,
    commands: &[LineCommand],
) {
    if start_y >= end_y {
        return;
    }

    let top = start_y as i64;
    let bottom = end_y as i64;

    for line in commands {
        let x0 = line.x0 as i64;
        let y0 = line.y0 as i64;
        let x1 = line.x1 as i64;
        let y1 = line.y1 as i64;

        if y0.max(y1) < top
            || y0.min(y1) >= bottom
        {
            continue;
        }

        let dx = (x1 - x0).abs();
        let dy = (y1 - y0).abs();

        let sx: i64 = if x0 < x1 { 1 } else { -1 };
        let sy: i64 = if y0 < y1 { 1 } else { -1 };

        // Horizontal lines
        if dy == 0 {
            let row = (y0 - top) as usize * width;

            let left = x0.min(x1) as usize;
            let right = x0.max(x1) as usize;

            pixels[row + left..row + right + 1]
    .simd_fill(line.color);

            continue;
        }

        // Skip directly to the first row in this band
        let skipped_y = if sy > 0 {
            (top - y0).max(0)
        } else {
            (y0 - (bottom - 1)).max(0)
        };

        let skipped_x = if skipped_y == 0 {
            0
        } else if dy >= dx {
            (skipped_y * dx + (dy - 1) / 2) / dy
        } else {
            let numerator =
                skipped_y * dx - (dx - 1) / 2;

            (numerator + dy - 1) / dy
        };

        let mut x = x0 + skipped_x * sx;
        let mut y = y0 + skipped_y * sy;

        let mut error =
            dx - dy - skipped_x * dy + skipped_y * dx;

        let mut index =
            (y - top) * width as i64 + x;

        let row_step = sy * width as i64;

        loop {
            pixels[index as usize] = line.color;

            if x == x1 && y == y1 {
                break;
            }

            let e2 = error * 2;

            if e2 > -dy {
                error -= dy;
                x += sx;
                index += sx;
            }

            if e2 < dx {
                error += dx;
                y += sy;

                if y < top || y >= bottom {
                    break;
                }

                index += row_step;
            }
        }
    }
}