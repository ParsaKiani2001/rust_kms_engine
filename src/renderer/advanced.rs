
use super::{Canvas, Color};

// ============================================================
// COLOR HELPERS
// ============================================================

fn with_alpha(color: Color, coverage: f64) -> Color {
    let alpha = (color.a as f64 * coverage.clamp(0.0, 1.0)).round() as u8;

    Color::new(color.r, color.g, color.b, alpha)
}

// ============================================================
// ANTI-ALIASING
// ============================================================

pub fn draw_aa_line(
    canvas: &mut Canvas,
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    thickness: f64,
    color: Color,
) {
    if thickness <= 0.0 {
        return;
    }

    let radius = thickness / 2.0;

    let min_x = (x0.min(x1) - radius - 1.0)
        .floor().max(0.0) as i32;

    let max_x = (x0.max(x1) + radius + 1.0)
        .ceil().min(canvas.width() as f64 - 1.0) as i32;

    let min_y = (y0.min(y1) - radius - 1.0)
        .floor().max(0.0) as i32;

    let max_y = (y0.max(y1) + radius + 1.0)
        .ceil().min(canvas.height() as f64 - 1.0) as i32;

    let dx = x1 - x0;
    let dy = y1 - y0;
    let length_squared = dx * dx + dy * dy;

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let px = x as f64 + 0.5;
            let py = y as f64 + 0.5;

            let t = if length_squared == 0.0 {
                0.0
            } else {
                (((px - x0) * dx + (py - y0) * dy)
                    / length_squared)
                    .clamp(0.0, 1.0)
            };

            let nearest_x = x0 + t * dx;
            let nearest_y = y0 + t * dy;

            let distance = (px - nearest_x)
                .hypot(py - nearest_y);

            let coverage = (radius + 0.5 - distance)
                .clamp(0.0, 1.0);

            if coverage > 0.0 {
                canvas.blend_pixel(
                    x,
                    y,
                    with_alpha(color, coverage),
                );
            }
        }
    }
}

pub fn draw_aa_circle(
    canvas: &mut Canvas,
    cx: f64,
    cy: f64,
    radius: f64,
    color: Color,
) {
    if radius < 0.0 {
        return;
    }

    let min_x = (cx - radius - 1.0).floor().max(0.0) as i32;
    let max_x = (cx + radius + 1.0)
        .ceil().min(canvas.width() as f64 - 1.0) as i32;

    let min_y = (cy - radius - 1.0).floor().max(0.0) as i32;
    let max_y = (cy + radius + 1.0)
        .ceil().min(canvas.height() as f64 - 1.0) as i32;

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let px = x as f64 + 0.5;
            let py = y as f64 + 0.5;

            let distance = (px - cx).hypot(py - cy);
            let coverage = (radius + 0.5 - distance)
                .clamp(0.0, 1.0);

            if coverage > 0.0 {
                canvas.blend_pixel(
                    x,
                    y,
                    with_alpha(color, coverage),
                );
            }
        }
    }
}

// ============================================================
// CLIPPING
// ============================================================

#[derive(Debug, Clone, Copy)]
pub struct ClipRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl ClipRect {
    pub fn contains(&self, x: i32, y: i32) -> bool {
        let right = self.x as i64 + self.width as i64;
        let bottom = self.y as i64 + self.height as i64;

        x >= self.x
            && y >= self.y
            && (x as i64) < right
            && (y as i64) < bottom
    }
}

pub fn draw_clipped_point(
    canvas: &mut Canvas,
    clip: ClipRect,
    x: i32,
    y: i32,
    color: Color,
) {
    if clip.contains(x, y) {
        canvas.set_pixel(x, y, color);
    }
}

pub fn draw_clipped_rect(
    canvas: &mut Canvas,
    clip: ClipRect,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    color: Color,
) {
    if width <= 0 || height <= 0 {
        return;
    }

    let left = (x as i64).max(clip.x as i64).max(0);
    let top = (y as i64).max(clip.y as i64).max(0);

    let right = (x as i64 + width as i64)
        .min(clip.x as i64 + clip.width as i64)
        .min(canvas.width() as i64);

    let bottom = (y as i64 + height as i64)
        .min(clip.y as i64 + clip.height as i64)
        .min(canvas.height() as i64);

    if left >= right || top >= bottom {
        return;
    }

    for py in top..bottom {
        for px in left..right {
            canvas.set_pixel(px as i32, py as i32, color);
        }
    }
}

// ============================================================
// LINEAR GRADIENT
// ============================================================

pub fn draw_linear_gradient_rect(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    start: Color,
    end: Color,
    horizontal: bool,
) {
    if width <= 0 || height <= 0 {
        return;
    }

    let left = (x as i64).max(0);
    let top = (y as i64).max(0);

    let right = (x as i64 + width as i64)
        .min(canvas.width() as i64);

    let bottom = (y as i64 + height as i64)
        .min(canvas.height() as i64);

    if left >= right || top >= bottom {
        return;
    }

    let denominator = if horizontal {
        (width - 1).max(1) as f64
    } else {
        (height - 1).max(1) as f64
    };

    for py in top..bottom {
        for px in left..right {
            let position = if horizontal {
                (px - x as i64) as f64 / denominator
            } else {
                (py - y as i64) as f64 / denominator
            }.clamp(0.0, 1.0);

            let interpolate = |a: u8, b: u8| -> u8 {
                (a as f64 * (1.0 - position)
                    + b as f64 * position)
                    .round() as u8
            };

            let color = Color::new(
                interpolate(start.r, end.r),
                interpolate(start.g, end.g),
                interpolate(start.b, end.b),
                interpolate(start.a, end.a),
            );

            canvas.set_pixel(px as i32, py as i32, color);
        }
    }
}

// ============================================================
// PATTERN FILL
// ============================================================

#[derive(Debug, Clone, Copy)]
pub enum Pattern {
    Checkerboard {
        cell_size: u32,
        first: Color,
        second: Color,
    },
    HorizontalLines {
        spacing: u32,
        color: Color,
        background: Color,
    },
    VerticalLines {
        spacing: u32,
        color: Color,
        background: Color,
    },
    Dots {
        spacing: u32,
        radius: u32,
        color: Color,
        background: Color,
    },
}

pub fn draw_pattern_rect(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    pattern: Pattern,
) {
    if width <= 0 || height <= 0 {
        return;
    }

    let left = (x as i64).max(0);
    let top = (y as i64).max(0);

    let right = (x as i64 + width as i64)
        .min(canvas.width() as i64);

    let bottom = (y as i64 + height as i64)
        .min(canvas.height() as i64);

    if left >= right || top >= bottom {
        return;
    }

    for py in top..bottom {
        for px in left..right {
            let local_x = (px - x as i64) as u64;
            let local_y = (py - y as i64) as u64;

            let color = match pattern {
                Pattern::Checkerboard {
                    cell_size,
                    first,
                    second,
                } => {
                    let size = cell_size.max(1) as u64;

                    if ((local_x / size) + (local_y / size)) % 2 == 0 {
                        first
                    } else {
                        second
                    }
                }

                Pattern::HorizontalLines {
                    spacing,
                    color,
                    background,
                } => {
                    let spacing = spacing.max(1) as u64;

                    if local_y % spacing == 0 {
                        color
                    } else {
                        background
                    }
                }

                Pattern::VerticalLines {
                    spacing,
                    color,
                    background,
                } => {
                    let spacing = spacing.max(1) as u64;

                    if local_x % spacing == 0 {
                        color
                    } else {
                        background
                    }
                }

                Pattern::Dots {
                    spacing,
                    radius,
                    color,
                    background,
                } => {
                    let spacing = spacing.max(1) as u64;
                    let radius = radius as u64;

                    let dx = local_x % spacing;
                    let dy = local_y % spacing;

                    if dx * dx + dy * dy <= radius * radius {
                        color
                    } else {
                        background
                    }
                }
            };

            canvas.set_pixel(px as i32, py as i32, color);
        }
    }
}


#[derive(Debug, Clone, Copy)]
pub enum StrokeStyle {
    Solid,
    Dashed {
        dash: i32,
        gap: i32,
    },
    Dotted {
        spacing: i32,
    },
}

#[derive(Debug, Clone, Copy)]
pub struct Stroke {
    pub width: f64,
    pub color: Color,
    pub style: StrokeStyle,
}

pub fn draw_stroke_line(
    canvas: &mut Canvas,
    start: (i32, i32),
    end: (i32, i32),
    stroke: Stroke,
) {
    match stroke.style {
        StrokeStyle::Solid => {
            draw_aa_line(
                canvas,
                start.0 as f64,
                start.1 as f64,
                end.0 as f64,
                end.1 as f64,
                stroke.width,
                stroke.color,
            );
        }

        StrokeStyle::Dashed { dash, gap } => {
            super::shapes::draw_dashed_line(
                canvas,
                start.0,
                start.1,
                end.0,
                end.1,
                dash,
                gap,
                stroke.color,
            );
        }

        StrokeStyle::Dotted { spacing } => {
            super::shapes::draw_dotted_line(
                canvas,
                start.0,
                start.1,
                end.0,
                end.1,
                spacing,
                stroke.color,
            );
        }
    }
}
