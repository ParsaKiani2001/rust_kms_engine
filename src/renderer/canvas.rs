use super::color::Color;
use super::simd::SimdFill;
use super::Image;
use super::surface::Surface;
use super::line_renderer::LineRenderer;
use super::text::TextDirection;
use super::text::{
    draw_shaped_text,
    draw_shaped_text_with_collection,
    layout_text,
    layout_text_with_collection,
    Font,
    FontCollection,
};
use crate::renderer::text::shape_text_with_collection;
use super::transform::Transform2D;
use crate::renderer::text::TextLayout;


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirtyRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

pub struct Canvas {
    dirty_tracking_suspended: bool,
    width: u32,
    height: u32,
    pixels: Vec<Color>,
    dirty_regions: Vec<DirtyRect>,
    clip: Option<DirtyRect>,
}

impl Canvas {
    pub fn new(width: u32, height: u32,) -> Self {
        Self {
            width,
            height,
            dirty_tracking_suspended: false,
            pixels: vec![Color::BLACK; (width as usize) * (height as usize)],
            clip: None,
            dirty_regions: vec![
    DirtyRect {
        x: 0,
        y: 0,
        width,
        height,
    }
],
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
#[inline]
pub fn blend_span(
    &mut self,
    y: i32,
    x0: i32,
    x1: i32,
    color: Color,
) {
    if color.a == 0
        || y < 0
        || y as u32 >= self.height
    {
        return;
    }

    let mut left = (x0 as i64).max(0);

    let mut right =
        (x1 as i64).min(self.width as i64);

    if let Some(clip) = self.clip {
        if (y as i64) < clip.y as i64
            || y as i64 >=
                clip.y as i64 + clip.height as i64
        {
            return;
        }

        left = left.max(clip.x as i64);

        right = right.min(
            clip.x as i64 + clip.width as i64
        );
    }

    if left >= right {
        return;
    }

    let offset =
        y as usize * self.width as usize;

    let start = offset + left as usize;
    let end = offset + right as usize;

    if color.a == 255 {
        self.pixels[start..end].simd_fill(color);
    } else if self.pixels[start..end]
        .iter()
        .all(|p| p.a == 255)
    {
        super::simd::blend::blend_opaque(
            &mut self.pixels[start..end],
            color,
        );
    } else {
        // Preserve the existing alpha calculation
        // for non-opaque destinations.
        for x in left..right {
            self.blend_pixel(x as i32, y, color);
        }

        return;
    }

    self.mark_dirty(
        left as u32,
        y as u32,
        (right - left) as u32,
        1,
    );
}

pub fn blend_rect(
    &mut self,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    color: Color,
) {
    if width <= 0
        || height <= 0
        || color.a == 0
    {
        return;
    }

    if color.a == 255 {
        self.fill_rect(
            x, y,
            width, height,
            color,
        );

        return;
    }

    let top = y.max(0);

    let bottom = y
        .saturating_add(height)
        .min(self.height.min(i32::MAX as u32) as i32);

    let right = x.saturating_add(width);

    if top >= bottom {
        return;
    }

    self.draw_batch(
        x,
        y,
        width,
        height,
        |canvas| {
            for py in top..bottom {
                canvas.blend_span(
                    py,
                    x,
                    right,
                    color,
                );
            }
        },
    );
}
    pub fn flush_lines(
    &mut self,
    renderer: &mut LineRenderer,
) {
    if renderer.commands().is_empty() {
        return;
    }

    let fallback = self.clip.is_some()
        || renderer.commands().iter().any(|line| {
            line.x0 < 0
                || line.y0 < 0
                || line.x1 < 0
                || line.y1 < 0
                || line.x0 as u32 >= self.width
                || line.x1 as u32 >= self.width
                || line.y0 as u32 >= self.height
                || line.y1 as u32 >= self.height
        });

    if fallback {
        for line in renderer.commands() {
            self.draw_line(
                line.x0,
                line.y0,
                line.x1,
                line.y1,
                line.color,
            );
        }

        renderer.clear();
        return;
    }

    renderer.render(
        &mut self.pixels,
        self.width as usize,
        self.height as usize,
    );

    self.mark_dirty(
        0,
        0,
        self.width,
        self.height,
    );
}

pub fn draw_text(
    &mut self,
    font: &Font,
    text: &str,
    x: i32,
    y: i32,
    size: f32,
    color: Color,
) -> (f32, f32) {
    self.draw_text_internal(
        font,
        text,
        x,
        y,
        size,
        None,
        color,
    )
}

pub fn draw_text_wrapped(
    &mut self,
    font: &Font,
    text: &str,
    x: i32,
    y: i32,
    size: f32,
    max_width: f32,
    color: Color,
) -> (f32, f32) {
    self.draw_text_internal(
        font,
        text,
        x,
        y,
        size,
        Some(max_width),
        color,
    )
}

fn draw_text_internal(
    &mut self,
    font: &Font,
    text: &str,
    x: i32,
    y: i32,
    size: f32,
    max_width: Option<f32>,
    color: Color,
) -> (f32, f32) {
    let layout = layout_text(
        font,
        text,
        size,
        max_width,
    );

    for (index, line) in layout.lines.iter().enumerate() {
        let baseline_y =
            y as f32 + size + index as f32 * layout.line_height;

        draw_shaped_text(
            self,
            font,
            line,
            x as f32,
            baseline_y,
            size,
            color,
        );
    }

    (layout.width, layout.height)
}


pub fn draw_image_scaled_bilinear(
    &mut self,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    image: &Image,
) {
    if width == 0 || height == 0 ||
       image.width() == 0 || image.height() == 0 {
        return;
    }

    self.draw_batch(
        x,
        y,
        width as i32,
        height as i32,
        |canvas| {
            for dy in 0..height {
                for dx in 0..width {
                    let src_x =
                        (dx as f64 + 0.5) * image.width() as f64
                        / width as f64 - 0.5;

                    let src_y =
                        (dy as f64 + 0.5) * image.height() as f64
                        / height as f64 - 0.5;

                    let color = image.sample_bilinear(src_x, src_y);

                    canvas.blend_pixel(
                        x + dx as i32,
                        y + dy as i32,
                        color,
                    );
                }
            }
        },
    );
}
pub fn draw_image_region(
    &mut self,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    image: &Image,
    src_x: u32,
    src_y: u32,
    src_width: u32,
    src_height: u32,
) {
    if width == 0 || height == 0 ||
       src_width == 0 || src_height == 0 {
        return;
    }

    if src_x >= image.width() || src_y >= image.height() {
        return;
    }

    let src_width = src_width.min(image.width() - src_x);
    let src_height = src_height.min(image.height() - src_y);

    self.draw_batch(
        x,
        y,
        width as i32,
        height as i32,
        |canvas| {
            for dy in 0..height {
                for dx in 0..width {
                    let ix = src_x
                        + ((dx as u64 * src_width as u64) / width as u64) as u32;

                    let iy = src_y
                        + ((dy as u64 * src_height as u64) / height as u64) as u32;

                    if let Some(color) = image.get_pixel(ix, iy) {
                        canvas.blend_pixel(
                            x + dx as i32,
                            y + dy as i32,
                            color,
                        );
                    }
                }
            }
        },
    );
}
    pub fn draw_image(&mut self, x: i32, y: i32, image: &Image) {
    self.draw_batch(
        x,
        y,
        image.width() as i32,
        image.height() as i32,
        |canvas| {
            for iy in 0..image.height() {
                for ix in 0..image.width() {
                    if let Some(color) = image.get_pixel(ix, iy) {
                        canvas.blend_pixel(
                            x + ix as i32,
                            y + iy as i32,
                            color,
                        );
                    }
                }
            }
        },
    );
}

pub fn draw_image_scaled(
    &mut self,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    image: &Image,
) {
    if width == 0 || height == 0 {
        return;
    }

    self.draw_batch(
        x,
        y,
        width as i32,
        height as i32,
        |canvas| {
            for dy in 0..height {
                for dx in 0..width {
                    let src_x = dx * image.width() / width;
                    let src_y = dy * image.height() / height;

                    if let Some(color) = image.get_pixel(src_x, src_y) {
                        canvas.blend_pixel(
                            x + dx as i32,
                            y + dy as i32,
                            color,
                        );
                    }
                }
            }
        },
    );
}
    pub fn with_clip<F>(
    &mut self,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    draw: F,
)
where
    F: FnOnce(&mut Canvas),
{
    let previous = self.clip;

    self.set_clip_rect(x, y, width, height);

    if let (Some(old), Some(current)) = (previous, self.clip) {
        let left = old.x.max(current.x);
        let top = old.y.max(current.y);

        let right = (old.x as u64 + old.width as u64)
            .min(current.x as u64 + current.width as u64);

        let bottom = (old.y as u64 + old.height as u64)
            .min(current.y as u64 + current.height as u64);

        self.clip = Some(DirtyRect {
            x: left,
            y: top,
            width: (right.saturating_sub(left as u64)) as u32,
            height: (bottom.saturating_sub(top as u64)) as u32,
        });
    }

    let result = std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| draw(self))
    );

    self.clip = previous;

    if let Err(payload) = result {
        std::panic::resume_unwind(payload);
    }
}
pub fn set_clip_rect(
    &mut self,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
) {
    if width <= 0 || height <= 0 {
        self.clip = Some(DirtyRect {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
        });

        return;
    }

    let left = (x as i64).max(0);
    let top = (y as i64).max(0);

    let right = (x as i64 + width as i64)
        .min(self.width as i64);

    let bottom = (y as i64 + height as i64)
        .min(self.height as i64);

    self.clip = Some(DirtyRect {
        x: left as u32,
        y: top as u32,
        width: (right - left).max(0) as u32,
        height: (bottom - top).max(0) as u32,
    });
}

pub fn reset_clip(&mut self) {
    self.clip = None;
}

pub fn clip_rect(&self) -> Option<DirtyRect> {
    self.clip
}
    pub fn fill_triangle(
    &mut self,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    color: Color,
) {
    let left = x0.min(x1).min(x2);
    let top = y0.min(y1).min(y2);

    let right = x0.max(x1).max(x2);
    let bottom = y0.max(y1).max(y2);

    let width = (right as i64 - left as i64 + 1)
        .min(i32::MAX as i64) as i32;

    let height = (bottom as i64 - top as i64 + 1)
        .min(i32::MAX as i64) as i32;

    self.draw_batch(left, top, width, height, |canvas| {
        super::shapes::draw_filled_triangle(
            canvas,
            x0, y0,
            x1, y1,
            x2, y2,
            color,
        );
    });
}
pub fn transform_point(
    &self,
    transform: &Transform2D,
    x: f64,
    y: f64,
) -> (i32, i32) {
    let (tx, ty) = transform.transform_point(x, y);

    (
        tx.round() as i32,
        ty.round() as i32,
    )
}

pub fn draw_transformed_line(
    &mut self,
    transform: &Transform2D,
    p0: (f64, f64),
    p1: (f64, f64),
    color: Color,
) {
    let p0 = self.transform_point(transform, p0.0, p0.1);
    let p1 = self.transform_point(transform, p1.0, p1.1);

    self.draw_line(
        p0.0, p0.1,
        p1.0, p1.1,
        color,
    );
}

pub fn fill_transformed_rect(
    &mut self,
    transform: &Transform2D,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    color: Color,
) {
    if width <= 0.0 || height <= 0.0 {
        return;
    }

    let points = [
        self.transform_point(transform, x, y),
        self.transform_point(transform, x + width, y),
        self.transform_point(transform, x + width, y + height),
        self.transform_point(transform, x, y + height),
    ];

    self.fill_polygon(&points, color);
}

pub fn draw_transformed_rect(
    &mut self,
    transform: &Transform2D,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    color: Color,
) {
    if width <= 0.0 || height <= 0.0 {
        return;
    }

    let points = [
        self.transform_point(transform, x, y),
        self.transform_point(transform, x + width, y),
        self.transform_point(transform, x + width, y + height),
        self.transform_point(transform, x, y + height),
    ];

    self.draw_polygon(&points, color);
}
pub fn draw_surface(&mut self, surface: &Surface) {
    let (x, y) = surface.position();

    let width = surface.canvas().width() as i32;
    let height = surface.canvas().height() as i32;

    if width <= 0 || height <= 0 || surface.opacity() == 0 {
        return;
    }

    self.draw_batch(x, y, width, height, |destination| {
        surface.composite_onto(destination);
    });
}
pub fn draw_triangle(
    &mut self,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    color: Color,
) {
    let left = x0.min(x1).min(x2);
    let top = y0.min(y1).min(y2);

    let right = x0.max(x1).max(x2);
    let bottom = y0.max(y1).max(y2);

    let width = (right as i64 - left as i64 + 1)
        .min(i32::MAX as i64) as i32;

    let height = (bottom as i64 - top as i64 + 1)
        .min(i32::MAX as i64) as i32;

    self.draw_batch(left, top, width, height, |canvas| {
        super::shapes::draw_line(canvas, x0, y0, x1, y1, color);
        super::shapes::draw_line(canvas, x1, y1, x2, y2, color);
        super::shapes::draw_line(canvas, x2, y2, x0, y0, color);
    });
}
fn draw_points_batch<F>(
    &mut self,
    points: &[(i32, i32)],
    draw: F,
)
where
    F: FnOnce(&mut Canvas),
{
    if points.is_empty() {
        return;
    }

    let mut left = i32::MAX;
    let mut top = i32::MAX;
    let mut right = i32::MIN;
    let mut bottom = i32::MIN;

    for &(x, y) in points {
        left = left.min(x);
        top = top.min(y);
        right = right.max(x);
        bottom = bottom.max(y);
    }

    let width = (right as i64 - left as i64 + 1)
        .min(i32::MAX as i64) as i32;

    let height = (bottom as i64 - top as i64 + 1)
        .min(i32::MAX as i64) as i32;

    self.draw_batch(left, top, width, height, draw);
}
pub fn draw_ellipse(
    &mut self,
    cx: i32,
    cy: i32,
    rx: i32,
    ry: i32,
    color: Color,
) {
    if rx < 0 || ry < 0 {
        return;
    }

    let diameter_x = rx.saturating_mul(2).saturating_add(1);
    let diameter_y = ry.saturating_mul(2).saturating_add(1);

    self.draw_batch(
        cx.saturating_sub(rx),
        cy.saturating_sub(ry),
        diameter_x,
        diameter_y,
        |canvas| {
            super::shapes::draw_ellipse(
                canvas, cx, cy, rx, ry, color,
            );
        },
    );
}

pub fn fill_ellipse(
    &mut self,
    cx: i32,
    cy: i32,
    rx: i32,
    ry: i32,
    color: Color,
) {
    if rx < 0 || ry < 0 {
        return;
    }

    let diameter_x = rx.saturating_mul(2).saturating_add(1);
    let diameter_y = ry.saturating_mul(2).saturating_add(1);

    self.draw_batch(
        cx.saturating_sub(rx),
        cy.saturating_sub(ry),
        diameter_x,
        diameter_y,
        |canvas| {
            super::shapes::draw_filled_ellipse(
                canvas, cx, cy, rx, ry, color,
            );
        },
    );
}
pub fn draw_rounded_rect(
    &mut self,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    radius: i32,
    color: Color,
) {
    if width <= 0 || height <= 0 || radius < 0 {
        return;
    }

    self.draw_batch(x, y, width, height, |canvas| {
        super::shapes::draw_rounded_rect(
            canvas, x, y, width, height, radius, color,
        );
    });
}
pub fn draw_polygon(
    &mut self,
    points: &[(i32, i32)],
    color: Color,
) {
    if points.len() < 2 {
        return;
    }

    self.draw_points_batch(points, |canvas| {
        super::shapes::draw_polygon(canvas, points, color);
    });
}

pub fn fill_polygon(
    &mut self,
    points: &[(i32, i32)],
    color: Color,
) {
    if points.len() < 3 {
        return;
    }

    self.draw_points_batch(points, |canvas| {
        super::shapes::draw_filled_polygon(canvas, points, color);
    });
}
pub fn draw_trapezoid(
    &mut self,
    top_left: (i32, i32),
    top_right: (i32, i32),
    bottom_right: (i32, i32),
    bottom_left: (i32, i32),
    color: Color,
) {
    let points = [
        top_left,
        top_right,
        bottom_right,
        bottom_left,
    ];

    self.draw_points_batch(&points, |canvas| {
        super::shapes::draw_trapezoid(
            canvas,
            top_left,
            top_right,
            bottom_right,
            bottom_left,
            color,
        );
    });
}

pub fn fill_trapezoid(
    &mut self,
    top_left: (i32, i32),
    top_right: (i32, i32),
    bottom_right: (i32, i32),
    bottom_left: (i32, i32),
    color: Color,
) {
    let points = [
        top_left,
        top_right,
        bottom_right,
        bottom_left,
    ];

    self.draw_points_batch(&points, |canvas| {
        super::shapes::draw_filled_trapezoid(
            canvas,
            top_left,
            top_right,
            bottom_right,
            bottom_left,
            color,
        );
    });
}

pub fn draw_parallelogram(
    &mut self,
    points: &[(i32, i32); 4],
    color: Color,
) {
    self.draw_points_batch(points, |canvas| {
        super::shapes::draw_parallelogram(
            canvas, points, color,
        );
    });
}

pub fn fill_parallelogram(
    &mut self,
    points: &[(i32, i32); 4],
    color: Color,
) {
    self.draw_points_batch(points, |canvas| {
        super::shapes::draw_filled_parallelogram(
            canvas, points, color,
        );
    });
}
pub fn draw_quadratic_bezier(
    &mut self,
    p0: (i32, i32),
    p1: (i32, i32),
    p2: (i32, i32),
    color: Color,
) {
    let points = [p0, p1, p2];

    self.draw_points_batch(&points, |canvas| {
        super::shapes::draw_quadratic_bezier(
            canvas, p0, p1, p2, color,
        );
    });
}

pub fn draw_cubic_bezier(
    &mut self,
    p0: (i32, i32),
    p1: (i32, i32),
    p2: (i32, i32),
    p3: (i32, i32),
    color: Color,
) {
    let points = [p0, p1, p2, p3];

    self.draw_points_batch(&points, |canvas| {
        super::shapes::draw_cubic_bezier(
            canvas, p0, p1, p2, p3, color,
        );
    });
}
pub fn draw_arc(
    &mut self,
    cx: i32,
    cy: i32,
    radius: i32,
    start_angle: f64,
    end_angle: f64,
    color: Color,
) {
    if radius < 0 {
        return;
    }

    let diameter = radius.saturating_mul(2).saturating_add(1);

    self.draw_batch(
        cx.saturating_sub(radius),
        cy.saturating_sub(radius),
        diameter,
        diameter,
        |canvas| {
            super::shapes::draw_arc(
                canvas, cx, cy, radius,
                start_angle, end_angle, color,
            );
        },
    );
}

pub fn draw_pie(
    &mut self,
    cx: i32,
    cy: i32,
    radius: i32,
    start_angle: f64,
    end_angle: f64,
    color: Color,
) {
    if radius < 0 {
        return;
    }

    let diameter = radius.saturating_mul(2).saturating_add(1);

    self.draw_batch(
        cx.saturating_sub(radius),
        cy.saturating_sub(radius),
        diameter,
        diameter,
        |canvas| {
            super::shapes::draw_pie(
                canvas, cx, cy, radius,
                start_angle, end_angle, color,
            );
        },
    );
}

pub fn draw_chord(
    &mut self,
    cx: i32,
    cy: i32,
    radius: i32,
    start_angle: f64,
    end_angle: f64,
    color: Color,
) {
    if radius < 0 {
        return;
    }

    let diameter = radius.saturating_mul(2).saturating_add(1);

    self.draw_batch(
        cx.saturating_sub(radius),
        cy.saturating_sub(radius),
        diameter,
        diameter,
        |canvas| {
            super::shapes::draw_chord(
                canvas, cx, cy, radius,
                start_angle, end_angle, color,
            );
        },
    );
}
pub fn draw_capsule(
    &mut self,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    radius: i32,
    color: Color,
) {
    if radius < 0 {
        return;
    }

    let left = x0.min(x1).saturating_sub(radius);
    let top = y0.min(y1).saturating_sub(radius);

    let right = x0.max(x1).saturating_add(radius);
    let bottom = y0.max(y1).saturating_add(radius);

    let width = (right as i64 - left as i64 + 1)
        .min(i32::MAX as i64) as i32;

    let height = (bottom as i64 - top as i64 + 1)
        .min(i32::MAX as i64) as i32;

    self.draw_batch(left, top, width, height, |canvas| {
        super::shapes::draw_capsule(
            canvas, x0, y0, x1, y1, radius, color,
        );
    });
}

pub fn draw_ring(
    &mut self,
    cx: i32,
    cy: i32,
    outer_radius: i32,
    inner_radius: i32,
    color: Color,
) {
    if outer_radius < 0 || inner_radius < 0 {
        return;
    }

    let diameter = outer_radius
        .saturating_mul(2)
        .saturating_add(1);

    self.draw_batch(
        cx.saturating_sub(outer_radius),
        cy.saturating_sub(outer_radius),
        diameter,
        diameter,
        |canvas| {
            super::shapes::draw_ring(
                canvas,
                cx,
                cy,
                outer_radius,
                inner_radius,
                color,
            );
        },
    );
}
pub fn draw_cross(
    &mut self,
    cx: i32,
    cy: i32,
    size: i32,
    thickness: i32,
    color: Color,
) {
    if size < 0 || thickness <= 0 {
        return;
    }

    let diameter = size.saturating_mul(2).saturating_add(1);

    self.draw_batch(
        cx.saturating_sub(size),
        cy.saturating_sub(size),
        diameter,
        diameter,
        |canvas| {
            super::shapes::draw_cross(
                canvas, cx, cy, size, thickness, color,
            );
        },
    );
}

pub fn draw_arrow(
    &mut self,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    head_length: i32,
    head_angle: f64,
    color: Color,
) {
    if head_length < 0 {
        return;
    }

    let left = x0.min(x1).saturating_sub(head_length);
    let top = y0.min(y1).saturating_sub(head_length);

    let right = x0.max(x1).saturating_add(head_length);
    let bottom = y0.max(y1).saturating_add(head_length);

    let width = (right as i64 - left as i64 + 1)
        .min(i32::MAX as i64) as i32;

    let height = (bottom as i64 - top as i64 + 1)
        .min(i32::MAX as i64) as i32;

    self.draw_batch(left, top, width, height, |canvas| {
        super::shapes::draw_arrow(
            canvas,
            x0, y0,
            x1, y1,
            head_length,
            head_angle,
            color,
        );
    });
}
   
pub(crate) fn draw_batch<F>(
    &mut self,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    draw: F,
)
where
    F: FnOnce(&mut Canvas),
{
    if width <= 0 || height <= 0 {
        return;
    }

    let left = (x as i64).max(0);
    let top = (y as i64).max(0);

    let right = (x as i64 + width as i64)
        .min(self.width as i64);

    let bottom = (y as i64 + height as i64)
        .min(self.height as i64);

    if left >= right || top >= bottom {
        return;
    }

    self.dirty_tracking_suspended = true;

    let result = std::panic::catch_unwind(
        std::panic::AssertUnwindSafe(|| draw(self))
    );

    self.dirty_tracking_suspended = false;

    if let Err(payload) = result {
        std::panic::resume_unwind(payload);
    }

    let mut dirty_left = left;
    let mut dirty_top = top;
    let mut dirty_right = right;
    let mut dirty_bottom = bottom;

    if let Some(clip) = self.clip {
        dirty_left = dirty_left.max(clip.x as i64);
        dirty_top = dirty_top.max(clip.y as i64);

        dirty_right = dirty_right.min(
            clip.x as i64 + clip.width as i64
        );

        dirty_bottom = dirty_bottom.min(
            clip.y as i64 + clip.height as i64
        );
    }

    if dirty_left < dirty_right && dirty_top < dirty_bottom {
        self.mark_dirty(
            dirty_left as u32,
            dirty_top as u32,
            (dirty_right - dirty_left) as u32,
            (dirty_bottom - dirty_top) as u32,
        );
    }
}

// ============================================================
// DRAWING API
// ============================================================
/*
pub fn fill_rect(
    &mut self,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    color: Color,
) {
    self.draw_batch(x, y, width, height, |canvas| {
        super::shapes::draw_filled_rect(
            canvas, x, y, width, height, color,
        );
    });
}

pub fn draw_rect(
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

    self.draw_batch(x, y, width, height, |canvas| {
        let right = (x as i64 + width as i64 - 1) as i32;
        let bottom = (y as i64 + height as i64 - 1) as i32;

        super::shapes::draw_line(canvas, x, y, right, y, color);
        super::shapes::draw_line(canvas, x, bottom, right, bottom, color);

        if height > 2 {
            super::shapes::draw_line(canvas, x, y + 1, x, bottom - 1, color);
        }

        if width > 2 {
            super::shapes::draw_line(canvas, right, y + 1, right, bottom - 1, color);
        }
    });
}
*/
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

    let mut left = (x as i64).max(0);
    let mut top = (y as i64).max(0);

    let mut right = (x as i64 + width as i64)
        .min(self.width as i64);

    let mut bottom = (y as i64 + height as i64)
        .min(self.height as i64);

    if let Some(clip) = self.clip {
        left = left.max(clip.x as i64);
        top = top.max(clip.y as i64);

        right = right.min(
            clip.x as i64 + clip.width as i64
        );

        bottom = bottom.min(
            clip.y as i64 + clip.height as i64
        );
    }

    if left >= right || top >= bottom {
        return;
    }

    let stride = self.width as usize;
    let left = left as usize;
    let right = right as usize;

    for py in top as usize..bottom as usize {
        let offset = py * stride;

        self.pixels[
    offset + left..offset + right
].simd_fill(color);
    }

    self.mark_dirty(
        left as u32,
        top as u32,
        (right - left) as u32,
        (bottom - top) as u32,
    );
}
#[inline]
fn draw_line_fast(
    &mut self,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    color: Color,
) {
    let stride = self.width as usize;

    let mut x = x0;
    let mut y = y0;

    let dx = (x1 as i64 - x0 as i64).abs();
    let dy = (y1 as i64 - y0 as i64).abs();

    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };

    let mut err = dx - dy;

    loop {
        self.pixels[
            y as usize * stride + x as usize
        ] = color;

        if x == x1 && y == y1 {
            break;
        }

        let e2 = err * 2;

        if e2 > -dy {
            err -= dy;
            x += sx;
        }

        if e2 < dx {
            err += dx;
            y += sy;
        }
    }
}

pub fn draw_line(
    &mut self,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    color: Color,
) {
    let left = x0.min(x1);
    let top = y0.min(y1);

    let width = (x0.max(x1) as i64 - left as i64 + 1)
        .min(i32::MAX as i64) as i32;

    let height = (y0.max(y1) as i64 - top as i64 + 1)
        .min(i32::MAX as i64) as i32;

    // Fallback for clipping and out-of-bounds lines
    if self.clip.is_some()
        || x0 < 0
        || y0 < 0
        || x1 < 0
        || y1 < 0
        || x0 as u32 >= self.width
        || x1 as u32 >= self.width
        || y0 as u32 >= self.height
        || y1 as u32 >= self.height
    {
        self.draw_batch(
            left,
            top,
            width,
            height,
            |canvas| {
                super::shapes::draw_line(
                    canvas,
                    x0, y0,
                    x1, y1,
                    color,
                );
            },
        );

        return;
    }

    let stride = self.width as isize;

    // Horizontal line
    if y0 == y1 {
        let start = y0 as usize * self.width as usize
            + left as usize;

        self.pixels[
    start..start + width as usize
].simd_fill(color);

    // Vertical line
    } else if x0 == x1 {
        let mut index = top as usize
            * self.width as usize
            + x0 as usize;

        for _ in 0..height {
            self.pixels[index] = color;
            index += self.width as usize;
        }

    // General line
    } else {
        let dx = (x1 as i64 - x0 as i64).abs();
        let dy = (y1 as i64 - y0 as i64).abs();

        let sx: isize = if x0 < x1 { 1 } else { -1 };

        let sy: isize = if y0 < y1 {
            stride
        } else {
            -stride
        };

        let mut index =
            y0 as isize * stride + x0 as isize;

        let end =
            y1 as isize * stride + x1 as isize;

        let mut error = dx - dy;

        loop {
            self.pixels[index as usize] = color;

            if index == end {
                break;
            }

            let e2 = error * 2;

            if e2 > -dy {
                error -= dy;
                index += sx;
            }

            if e2 < dx {
                error += dx;
                index += sy;
            }
        }
    }

    self.mark_dirty(
        left as u32,
        top as u32,
        width as u32,
        height as u32,
    );
}

#[inline]
pub(crate) fn fill_span(
    &mut self,
    y: i64,
    x0: i64,
    x1: i64,
    color: Color,
) {
    if y < 0 || y >= self.height as i64 {
        return;
    }

    let mut left = x0.max(0);
    let mut right = x1.min(self.width as i64);

    if let Some(clip) = self.clip {
        if y < clip.y as i64
            || y >= clip.y as i64 + clip.height as i64
        {
            return;
        }

        left = left.max(clip.x as i64);

        right = right.min(
            clip.x as i64 + clip.width as i64
        );
    }

    if left >= right {
        return;
    }

    let offset = y as usize * self.width as usize;

    self.pixels[
    offset + left as usize..
    offset + right as usize
].simd_fill(color);

    self.mark_dirty(
        left as u32,
        y as u32,
        (right - left) as u32,
        1,
    );
}
pub fn fill_circle(
    &mut self,
    cx: i32,
    cy: i32,
    radius: i32,
    color: Color,
) {
    if radius < 0 {
        return;
    }

    let diameter = radius.saturating_mul(2).saturating_add(1);

    self.draw_batch(
        cx.saturating_sub(radius),
        cy.saturating_sub(radius),
        diameter,
        diameter,
        |canvas| {
            super::shapes::draw_filled_circle(
                canvas, cx, cy, radius, color,
            );
        },
    );
}

pub fn draw_circle(
    &mut self,
    cx: i32,
    cy: i32,
    radius: i32,
    color: Color,
) {
    if radius < 0 {
        return;
    }

    let diameter = radius.saturating_mul(2).saturating_add(1);

    self.draw_batch(
        cx.saturating_sub(radius),
        cy.saturating_sub(radius),
        diameter,
        diameter,
        |canvas| {
            super::shapes::draw_circle(
                canvas, cx, cy, radius, color,
            );
        },
    );
}

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    fn mark_dirty(&mut self, x: u32, y: u32, width: u32, height: u32) {
        if self.dirty_tracking_suspended {
    return;
}
    if width == 0 || height == 0 {
        return;
    }

    let mut merged = DirtyRect {
        x,
        y,
        width,
        height,
    };

    let mut i = 0;
    if self.dirty_regions.len() == 1 {
    let region = self.dirty_regions[0];

    if region.x == 0
        && region.y == 0
        && region.width == self.width
        && region.height == self.height
    {
        return;
    }
}
    while i < self.dirty_regions.len() {
        let current = self.dirty_regions[i];

        let merged_right = merged.x + merged.width;
        let merged_bottom = merged.y + merged.height;

        let current_right = current.x + current.width;
        let current_bottom = current.y + current.height;

        let separated =
            current.x > merged_right ||
            merged.x > current_right ||
            current.y > merged_bottom ||
            merged.y > current_bottom;

        if !separated {
            let min_x = merged.x.min(current.x);
            let min_y = merged.y.min(current.y);

            let max_x = merged_right.max(current_right);
            let max_y = merged_bottom.max(current_bottom);

            merged = DirtyRect {
                x: min_x,
                y: min_y,
                width: max_x - min_x,
                height: max_y - min_y,
            };

            self.dirty_regions.remove(i);

            // بررسی مجدد از ابتدا؛ چون مستطیل بزرگ‌تر شده است.
            i = 0;
        } else {
            i += 1;
        }
    }

    self.dirty_regions.push(merged);
}

   pub fn is_dirty(&self) -> bool {
    !self.dirty_regions.is_empty()
}

    pub fn dirty_regions(&self) -> &[DirtyRect] {
    &self.dirty_regions
}

    pub fn clear_dirty(&mut self) {
    self.dirty_regions.clear();
}

    pub fn clear(&mut self, color: Color) {
        if self.pixels.iter().all(|pixel| *pixel == color) {
        return;
    }

    self.pixels.simd_fill(color);

    self.dirty_regions.clear();

    self.mark_dirty(0, 0, self.width, self.height);
    }

    pub fn pixels(&self) -> &[Color] {
        &self.pixels
    }

    pub fn set_pixel(&mut self, x: i32, y: i32, color: Color) {
    if x < 0 || y < 0 {
        return;
    }

    let x = x as u32;
    let y = y as u32;

    if x >= self.width || y >= self.height {
        return;
    }

    if let Some(clip) = self.clip {
        if x < clip.x
            || y < clip.y
            || x >= clip.x + clip.width
            || y >= clip.y + clip.height
        {
            return;
        }
    }

    let index = y as usize * self.width as usize + x as usize;

    if self.pixels[index] == color {
        return;
    }

    self.pixels[index] = color;

    self.mark_dirty(x, y, 1, 1);
}

   pub fn blend_pixel(&mut self, x: i32, y: i32, source: Color) {
   if source.a == 255 {
    self.set_pixel(x, y, source);
    return;
}
    if x < 0 || y < 0 {
        return;
    }

    let x = x as u32;
    let y = y as u32;

    if x >= self.width || y >= self.height {
        return;
    }

    if let Some(clip) = self.clip {
        if x < clip.x
            || y < clip.y
            || x >= clip.x + clip.width
            || y >= clip.y + clip.height
        {
            return;
        }
    }

    let index = y as usize * self.width as usize + x as usize;
    let destination = self.pixels[index];

    let sa = source.a as u64;
    let da = destination.a as u64;

    let alpha_numerator = sa * 255 + da * (255 - sa);

    let result = if alpha_numerator == 0 {
        Color::new(0, 0, 0, 0)
    } else {
        let blend_channel = |src: u8, dst: u8| -> u8 {
            let numerator =
                src as u64 * sa * 255
                + dst as u64 * da * (255 - sa);

            ((numerator + alpha_numerator / 2) / alpha_numerator) as u8
        };

        let alpha = ((alpha_numerator + 127) / 255) as u8;

        Color::new(
            blend_channel(source.r, destination.r),
            blend_channel(source.g, destination.g),
            blend_channel(source.b, destination.b),
            alpha,
        )
    };

    if result == destination {
        return;
    }

    self.pixels[index] = result;

    self.mark_dirty(x, y, 1, 1);
}

    pub fn dirty_rect(&self) -> Option<DirtyRect> {
    let first = *self.dirty_regions.first()?;

    let mut result = first;

    for rect in self.dirty_regions.iter().skip(1) {
        let min_x = result.x.min(rect.x);
        let min_y = result.y.min(rect.y);

        let max_x = (result.x + result.width)
            .max(rect.x + rect.width);

        let max_y = (result.y + result.height)
            .max(rect.y + rect.height);

        result = DirtyRect {
            x: min_x,
            y: min_y,
            width: max_x - min_x,
            height: max_y - min_y,
        };
    }

    Some(result)
}
}

#[cfg(test)]
mod alpha_tests {
    use super::*;

    #[test]
    fn alpha_matches_blend_pixel() {
        let mut reference = Canvas::new(73, 1);
        let mut optimized = Canvas::new(73, 1);

        for alpha in 0..=255u8 {
            for x in 0..73 {
                let c = Color::new(
                    (x * 3) as u8,
                    (x * 7) as u8,
                    (x * 13) as u8,
                    255,
                );

                reference.set_pixel(x, 0, c);
                optimized.set_pixel(x, 0, c);
            }

            let source = Color::new(
                217,
                43,
                158,
                alpha,
            );

            for x in 1..72 {
                reference.blend_pixel(
                    x,
                    0,
                    source,
                );
            }

            optimized.blend_span(
                0,
                1,
                72,
                source,
            );

            assert_eq!(
                reference.pixels(),
                optimized.pixels(),
                "Alpha mismatch at {}",
                alpha
            );
        }
    }
}