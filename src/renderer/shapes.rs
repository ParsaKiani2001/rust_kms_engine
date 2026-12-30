use std::sync::LazyLock;
use super::canvas::Canvas;
use super::color::Color;

const MAX_CACHED_RADIUS: usize = 64;

static CIRCLE_CACHE: LazyLock<Vec<Vec<i32>>> =
    LazyLock::new(|| {
        (0..=MAX_CACHED_RADIUS)
            .map(|radius| {
                let r = radius as i64;

                (0..=r)
                    .map(|y| {
                        ((r * r - y * y) as f64)
                            .sqrt() as i32
                    })
                    .collect()
            })
            .collect()
    });
// ============================================================
// POINT
// ============================================================

pub fn draw_point(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    color: Color,
) {
    canvas.set_pixel(x, y, color);
}

pub fn draw_thick_point(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    radius: i32,
    color: Color,
) {
    draw_filled_circle(canvas, x, y, radius, color);
}

// ============================================================
// LINE
// ============================================================

pub fn draw_line(
    canvas: &mut Canvas,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    color: Color,
) {
    let dx = (x1 as i64 - x0 as i64).abs();
    let dy = (y1 as i64 - y0 as i64).abs();

    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };

    let mut error = dx - dy;
    let mut x = x0;
    let mut y = y0;

    loop {
        canvas.set_pixel(x, y, color);

        if x == x1 && y == y1 {
            break;
        }

        let e2 = 2 * error;

        if e2 > -dy {
            error -= dy;
            x += sx;
        }

        if e2 < dx {
            error += dx;
            y += sy;
        }
    }
}

pub fn draw_thick_line(
    canvas: &mut Canvas,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    thickness: i32,
    color: Color,
) {
    if thickness <= 0 {
        return;
    }

    let dx = x1 as f64 - x0 as f64;
    let dy = y1 as f64 - y0 as f64;
    let length = dx.hypot(dy);

    let steps = length.ceil() as i32;
    let radius = thickness / 2;

    if steps == 0 {
        draw_thick_point(canvas, x0, y0, radius, color);
        return;
    }

    for i in 0..=steps {
        let t = i as f64 / steps as f64;
        let x = (x0 as f64 + dx * t).round() as i32;
        let y = (y0 as f64 + dy * t).round() as i32;

        draw_thick_point(canvas, x, y, radius, color);
    }
}

pub fn draw_dashed_line(
    canvas: &mut Canvas,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    dash_length: i32,
    gap_length: i32,
    color: Color,
) {
    if dash_length <= 0 || gap_length < 0 {
        return;
    }

    let dx = x1 as f64 - x0 as f64;
    let dy = y1 as f64 - y0 as f64;
    let length = dx.hypot(dy);

    if length == 0.0 {
        draw_point(canvas, x0, y0, color);
        return;
    }

    let pattern = (dash_length + gap_length) as f64;
    let mut distance = 0.0;

    while distance <= length {
        let end = (distance + dash_length as f64).min(length);

        let t0 = distance / length;
        let t1 = end / length;

        draw_line(
            canvas,
            (x0 as f64 + dx * t0).round() as i32,
            (y0 as f64 + dy * t0).round() as i32,
            (x0 as f64 + dx * t1).round() as i32,
            (y0 as f64 + dy * t1).round() as i32,
            color,
        );

        distance += pattern;
    }
}

pub fn draw_dotted_line(
    canvas: &mut Canvas,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    spacing: i32,
    color: Color,
) {
    if spacing <= 0 {
        return;
    }

    let dx = x1 as f64 - x0 as f64;
    let dy = y1 as f64 - y0 as f64;
    let length = dx.hypot(dy);

    if length == 0.0 {
        draw_point(canvas, x0, y0, color);
        return;
    }

    let mut distance = 0.0;

    while distance <= length {
        let t = distance / length;

        draw_point(
            canvas,
            (x0 as f64 + dx * t).round() as i32,
            (y0 as f64 + dy * t).round() as i32,
            color,
        );

        distance += spacing as f64;
    }
}

// ============================================================
// POLYLINE
// ============================================================

pub fn draw_polyline(
    canvas: &mut Canvas,
    points: &[(i32, i32)],
    color: Color,
) {
    if points.len() < 2 {
        return;
    }

    for i in 0..points.len() - 1 {
        draw_line(
            canvas,
            points[i].0,
            points[i].1,
            points[i + 1].0,
            points[i + 1].1,
            color,
        );
    }
}

// ============================================================
// RECTANGLE
// ============================================================

pub fn draw_rect(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    color: Color,
) {
    if width <= 0 || height <= 0 {
        return;
    }

    let right = (x as i64 + width as i64)
        .min(i32::MAX as i64) as i32;

    let bottom = (y as i64 + height as i64)
        .min(i32::MAX as i64) as i32;

    for py in y.max(0)..bottom.min(canvas.height() as i32) {
        for px in x.max(0)..right.min(canvas.width() as i32) {
            canvas.set_pixel(px, py, color);
        }
    }
}

pub fn draw_filled_rect(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    color: Color,
) {
    draw_rect(canvas, x, y, width, height, color);
}

// ============================================================
// CIRCLE
// ============================================================

pub fn draw_circle(
    canvas: &mut Canvas,
    cx: i32,
    cy: i32,
    radius: i32,
    color: Color,
) {
    if radius < 0 {
        return;
    }

    let mut x = radius;
    let mut y = 0;
    let mut decision = 1 - radius;

    while x >= y {
        let points = [
            (cx + x, cy + y),
            (cx + y, cy + x),
            (cx - y, cy + x),
            (cx - x, cy + y),
            (cx - x, cy - y),
            (cx - y, cy - x),
            (cx + y, cy - x),
            (cx + x, cy - y),
        ];

        for (px, py) in points {
            canvas.set_pixel(px, py, color);
        }

        y += 1;

        if decision <= 0 {
            decision += 2 * y + 1;
        } else {
            x -= 1;
            decision += 2 * (y - x) + 1;
        }
    }
}
/*
pub fn draw_filled_circle(
    canvas: &mut Canvas,
    cx: i32,
    cy: i32,
    radius: i32,
    color: Color,
) {
    if radius < 0 {
        return;
    }

    let r = radius as i64;
    let radius_squared = r * r;

    for y in -r..=r {
        let remaining = radius_squared - y * y;

        let extent = (remaining as f64).sqrt() as i64;

        for x in -extent..=extent {
            let px = cx as i64 + x;
            let py = cy as i64 + y;

            if px >= 0
                && py >= 0
                && px < canvas.width() as i64
                && py < canvas.height() as i64
            {
                canvas.set_pixel(px as i32, py as i32, color);
            }
        }
    }
}
*/
pub fn draw_filled_circle(
    canvas: &mut Canvas,
    cx: i32,
    cy: i32,
    radius: i32,
    color: Color,
) {
    if radius < 0 {
        return;
    }

    let r = radius as i64;
    let cx = cx as i64;
    let cy = cy as i64;

    let start_y = (-r).max(-cy);

    let end_y = r.min(
        canvas.height() as i64 - 1 - cy
    );

    if start_y > end_y {
        return;
    }

    // Cached circles
    if radius as usize <= MAX_CACHED_RADIUS {
        let cache = &CIRCLE_CACHE[radius as usize];

        for y in start_y..=end_y {
            let extent =
                cache[y.unsigned_abs() as usize] as i64;

            canvas.fill_span(
                cy + y,
                cx - extent,
                cx + extent + 1,
                color,
            );
        }

        return;
    }

    // Large circles
    let r2 = r * r;

    for y in start_y..=end_y {
        let extent =
            ((r2 - y * y) as f64).sqrt() as i64;

        canvas.fill_span(
            cy + y,
            cx - extent,
            cx + extent + 1,
            color,
        );
    }
}
// ============================================================
// ELLIPSE
// ============================================================

pub fn draw_filled_ellipse(
    canvas: &mut Canvas,
    cx: i32,
    cy: i32,
    rx: i32,
    ry: i32,
    color: Color,
) {
    if rx <= 0 || ry <= 0 {
        return;
    }

    let rx2 = rx as f64 * rx as f64;
    let ry2 = ry as f64 * ry as f64;

    for y in -ry..=ry {
        let ratio = 1.0 - (y as f64 * y as f64 / ry2);

        if ratio < 0.0 {
            continue;
        }

        let extent = (rx as f64 * ratio.sqrt()) as i32;

        for x in -extent..=extent {
            let px = cx as i64 + x as i64;
            let py = cy as i64 + y as i64;

            if px >= 0
                && py >= 0
                && px < canvas.width() as i64
                && py < canvas.height() as i64
            {
                canvas.set_pixel(px as i32, py as i32, color);
            }
        }
    }
}

pub fn draw_ellipse(
    canvas: &mut Canvas,
    cx: i32,
    cy: i32,
    rx: i32,
    ry: i32,
    color: Color,
) {
    if rx <= 0 || ry <= 0 {
        return;
    }

    let steps = (rx.max(ry) as usize * 8).max(32);

    for i in 0..=steps {
        let angle = std::f64::consts::TAU * i as f64 / steps as f64;

        let x = cx as f64 + rx as f64 * angle.cos();
        let y = cy as f64 + ry as f64 * angle.sin();

        canvas.set_pixel(x.round() as i32, y.round() as i32, color);
    }
}

// ============================================================
// ROUNDED RECTANGLE
// ============================================================

pub fn draw_rounded_rect(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    radius: i32,
    color: Color,
) {
    if width <= 0 || height <= 0 {
        return;
    }

    let r = radius.max(0).min(width / 2).min(height / 2);

    for py in y.max(0)..(y as i64 + height as i64)
        .min(canvas.height() as i64) as i32
    {
        for px in x.max(0)..(x as i64 + width as i64)
            .min(canvas.width() as i64) as i32
        {
            let nearest_x = px.clamp(x + r, x + width - r - 1);
            let nearest_y = py.clamp(y + r, y + height - r - 1);

            let dx = px as i64 - nearest_x as i64;
            let dy = py as i64 - nearest_y as i64;

            if dx * dx + dy * dy <= r as i64 * r as i64 {
                canvas.set_pixel(px, py, color);
            }
        }
    }
}

// ============================================================
// TRIANGLE
// ============================================================

pub fn draw_filled_triangle(
    canvas: &mut Canvas,
    x0: i32, y0: i32,
    x1: i32, y1: i32,
    x2: i32, y2: i32,
    color: Color,
) {
    let edge = |ax: i32, ay: i32, bx: i32, by: i32, px: i32, py: i32| -> i128 {
        (px as i128 - ax as i128) * (by as i128 - ay as i128)
            - (py as i128 - ay as i128) * (bx as i128 - ax as i128)
    };

    let area = edge(x0, y0, x1, y1, x2, y2);

    if area == 0 {
        return;
    }

    let min_x = x0.min(x1).min(x2).max(0);
    let max_x = x0.max(x1).max(x2).min(canvas.width() as i32 - 1);

    let min_y = y0.min(y1).min(y2).max(0);
    let max_y = y0.max(y1).max(y2).min(canvas.height() as i32 - 1);

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let w0 = edge(x1, y1, x2, y2, x, y);
            let w1 = edge(x2, y2, x0, y0, x, y);
            let w2 = edge(x0, y0, x1, y1, x, y);

            let inside = if area > 0 {
                w0 >= 0 && w1 >= 0 && w2 >= 0
            } else {
                w0 <= 0 && w1 <= 0 && w2 <= 0
            };

            if inside {
                canvas.set_pixel(x, y, color);
            }
        }
    }
}

// ============================================================
// POLYGON
// ============================================================

pub fn draw_polygon(
    canvas: &mut Canvas,
    points: &[(i32, i32)],
    color: Color,
) {
    if points.len() < 2 {
        return;
    }

    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];

        draw_line(canvas, a.0, a.1, b.0, b.1, color);
    }
}

pub fn draw_filled_polygon(
    canvas: &mut Canvas,
    points: &[(i32, i32)],
    color: Color,
) {
    if points.len() < 3 {
        return;
    }

    let min_y = points.iter().map(|p| p.1).min().unwrap().max(0);

    let max_y = points.iter()
        .map(|p| p.1)
        .max()
        .unwrap()
        .min(canvas.height() as i32 - 1);

    for y in min_y..=max_y {
        let mut intersections: Vec<f64> = Vec::new();

        for i in 0..points.len() {
            let (x1, y1) = points[i];
            let (x2, y2) = points[(i + 1) % points.len()];

            if (y1 <= y && y < y2) || (y2 <= y && y < y1) {
                let x = x1 as f64
                    + (y - y1) as f64
                    * (x2 - x1) as f64
                    / (y2 - y1) as f64;

                intersections.push(x);
            }
        }

        intersections.sort_by(|a, b| a.total_cmp(b));

        for pair in intersections.chunks_exact(2) {
            let start = (pair[0].ceil() as i32).max(0);
            let end = (pair[1].floor() as i32)
                .min(canvas.width() as i32 - 1);

            for x in start..=end {
                canvas.set_pixel(x, y, color);
            }
        }
    }
}

// ============================================================
// TRAPEZOID
// ============================================================

pub fn draw_filled_trapezoid(
    canvas: &mut Canvas,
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

    draw_filled_polygon(canvas, &points, color);
}

pub fn draw_trapezoid(
    canvas: &mut Canvas,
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

    draw_polygon(canvas, &points, color);
}

// ============================================================
// PARALLELOGRAM / DIAMOND
// ============================================================

pub fn draw_parallelogram(
    canvas: &mut Canvas,
    points: &[(i32, i32); 4],
    color: Color,
) {
    draw_polygon(canvas, points, color);
}

pub fn draw_filled_parallelogram(
    canvas: &mut Canvas,
    points: &[(i32, i32); 4],
    color: Color,
) {
    draw_filled_polygon(canvas, points, color);
}

pub fn draw_diamond(
    canvas: &mut Canvas,
    cx: i32,
    cy: i32,
    width: i32,
    height: i32,
    color: Color,
) {
    let points = [
        (cx, cy - height / 2),
        (cx + width / 2, cy),
        (cx, cy + height / 2),
        (cx - width / 2, cy),
    ];

    draw_filled_polygon(canvas, &points, color);
}

// ============================================================
// REGULAR POLYGON / STAR
// ============================================================

pub fn draw_regular_polygon(
    canvas: &mut Canvas,
    cx: i32,
    cy: i32,
    radius: i32,
    sides: usize,
    color: Color,
) {
    if sides < 3 || radius <= 0 {
        return;
    }

    let points: Vec<(i32, i32)> = (0..sides)
        .map(|i| {
            let angle = std::f64::consts::TAU * i as f64 / sides as f64
                - std::f64::consts::FRAC_PI_2;

            (
                (cx as f64 + radius as f64 * angle.cos()).round() as i32,
                (cy as f64 + radius as f64 * angle.sin()).round() as i32,
            )
        })
        .collect();

    draw_filled_polygon(canvas, &points, color);
}

pub fn draw_star(
    canvas: &mut Canvas,
    cx: i32,
    cy: i32,
    outer_radius: i32,
    inner_radius: i32,
    points_count: usize,
    color: Color,
) {
    if points_count < 2 || outer_radius <= 0 || inner_radius < 0 {
        return;
    }

    let mut points = Vec::with_capacity(points_count * 2);

    for i in 0..points_count * 2 {
        let radius = if i % 2 == 0 {
            outer_radius
        } else {
            inner_radius
        };

        let angle = std::f64::consts::PI * i as f64 / points_count as f64
            - std::f64::consts::FRAC_PI_2;

        points.push((
            (cx as f64 + radius as f64 * angle.cos()).round() as i32,
            (cy as f64 + radius as f64 * angle.sin()).round() as i32,
        ));
    }

    draw_filled_polygon(canvas, &points, color);
}

// ============================================================
// ARC / PIE / CHORD
// Angles are in radians.
// ============================================================

pub fn draw_arc(
    canvas: &mut Canvas,
    cx: i32,
    cy: i32,
    radius: i32,
    start_angle: f64,
    end_angle: f64,
    color: Color,
) {
    if radius < 0 || !start_angle.is_finite() || !end_angle.is_finite() {
        return;
    }

    let sweep = end_angle - start_angle;
    let steps = ((sweep.abs() * radius as f64).ceil() as usize).max(1);

    for i in 0..=steps {
        let angle = start_angle + sweep * i as f64 / steps as f64;

        let x = cx as f64 + radius as f64 * angle.cos();
        let y = cy as f64 + radius as f64 * angle.sin();

        canvas.set_pixel(x.round() as i32, y.round() as i32, color);
    }
}

pub fn draw_pie(
    canvas: &mut Canvas,
    cx: i32,
    cy: i32,
    radius: i32,
    start_angle: f64,
    end_angle: f64,
    color: Color,
) {
    if radius <= 0 {
        return;
    }

    let sweep = end_angle - start_angle;
    let steps = ((sweep.abs() * radius as f64).ceil() as usize).max(1);

    let mut points = Vec::with_capacity(steps + 2);
    points.push((cx, cy));

    for i in 0..=steps {
        let angle = start_angle + sweep * i as f64 / steps as f64;

        points.push((
            (cx as f64 + radius as f64 * angle.cos()).round() as i32,
            (cy as f64 + radius as f64 * angle.sin()).round() as i32,
        ));
    }

    draw_filled_polygon(canvas, &points, color);
}

pub fn draw_chord(
    canvas: &mut Canvas,
    cx: i32,
    cy: i32,
    radius: i32,
    start_angle: f64,
    end_angle: f64,
    color: Color,
) {
    if radius <= 0 {
        return;
    }

    let sweep = end_angle - start_angle;
    let steps = ((sweep.abs() * radius as f64).ceil() as usize).max(1);

    let mut points = Vec::with_capacity(steps + 1);

    for i in 0..=steps {
        let angle = start_angle + sweep * i as f64 / steps as f64;

        points.push((
            (cx as f64 + radius as f64 * angle.cos()).round() as i32,
            (cy as f64 + radius as f64 * angle.sin()).round() as i32,
        ));
    }

    draw_filled_polygon(canvas, &points, color);
}

// ============================================================
// BEZIER CURVES
// ============================================================

pub fn draw_quadratic_bezier(
    canvas: &mut Canvas,
    p0: (i32, i32),
    p1: (i32, i32),
    p2: (i32, i32),
    color: Color,
) {
    let steps = 100;

    let mut previous = p0;

    for i in 1..=steps {
        let t = i as f64 / steps as f64;
        let u = 1.0 - t;

        let x = u * u * p0.0 as f64
            + 2.0 * u * t * p1.0 as f64
            + t * t * p2.0 as f64;

        let y = u * u * p0.1 as f64
            + 2.0 * u * t * p1.1 as f64
            + t * t * p2.1 as f64;

        let current = (x.round() as i32, y.round() as i32);

        draw_line(
            canvas,
            previous.0,
            previous.1,
            current.0,
            current.1,
            color,
        );

        previous = current;
    }
}

pub fn draw_cubic_bezier(
    canvas: &mut Canvas,
    p0: (i32, i32),
    p1: (i32, i32),
    p2: (i32, i32),
    p3: (i32, i32),
    color: Color,
) {
    let steps = 150;

    let mut previous = p0;

    for i in 1..=steps {
        let t = i as f64 / steps as f64;
        let u = 1.0 - t;

        let x = u.powi(3) * p0.0 as f64
            + 3.0 * u.powi(2) * t * p1.0 as f64
            + 3.0 * u * t.powi(2) * p2.0 as f64
            + t.powi(3) * p3.0 as f64;

        let y = u.powi(3) * p0.1 as f64
            + 3.0 * u.powi(2) * t * p1.1 as f64
            + 3.0 * u * t.powi(2) * p2.1 as f64
            + t.powi(3) * p3.1 as f64;

        let current = (x.round() as i32, y.round() as i32);

        draw_line(
            canvas,
            previous.0,
            previous.1,
            current.0,
            current.1,
            color,
        );

        previous = current;
    }
}

// ============================================================
// CAPSULE / RING / CROSS / ARROW
// ============================================================

pub fn draw_capsule(
    canvas: &mut Canvas,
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

    let dx = x1 as f64 - x0 as f64;
    let dy = y1 as f64 - y0 as f64;
    let length = dx.hypot(dy);

    if length == 0.0 {
        draw_filled_circle(canvas, x0, y0, radius, color);
        return;
    }

    let nx = -dy / length * radius as f64;
    let ny = dx / length * radius as f64;

    let points = [
        ((x0 as f64 + nx) as i32, (y0 as f64 + ny) as i32),
        ((x1 as f64 + nx) as i32, (y1 as f64 + ny) as i32),
        ((x1 as f64 - nx) as i32, (y1 as f64 - ny) as i32),
        ((x0 as f64 - nx) as i32, (y0 as f64 - ny) as i32),
    ];

    draw_filled_polygon(canvas, &points, color);
    draw_filled_circle(canvas, x0, y0, radius, color);
    draw_filled_circle(canvas, x1, y1, radius, color);
}

pub fn draw_ring(
    canvas: &mut Canvas,
    cx: i32,
    cy: i32,
    outer_radius: i32,
    inner_radius: i32,
    color: Color,
) {
    if outer_radius < 0 || inner_radius < 0 || inner_radius > outer_radius {
        return;
    }

    let outer2 = outer_radius as i64 * outer_radius as i64;
    let inner2 = inner_radius as i64 * inner_radius as i64;

    for y in -outer_radius..=outer_radius {
        for x in -outer_radius..=outer_radius {
            let distance = x as i64 * x as i64 + y as i64 * y as i64;

            if distance <= outer2 && distance >= inner2 {
                let px = cx as i64 + x as i64;
                let py = cy as i64 + y as i64;

                if px >= 0
                    && py >= 0
                    && px < canvas.width() as i64
                    && py < canvas.height() as i64
                {
                    canvas.set_pixel(px as i32, py as i32, color);
                }
            }
        }
    }
}

pub fn draw_cross(
    canvas: &mut Canvas,
    cx: i32,
    cy: i32,
    size: i32,
    thickness: i32,
    color: Color,
) {
    if size <= 0 || thickness <= 0 {
        return;
    }

    draw_rect(
        canvas,
        cx - thickness / 2,
        cy - size / 2,
        thickness,
        size,
        color,
    );

    draw_rect(
        canvas,
        cx - size / 2,
        cy - thickness / 2,
        size,
        thickness,
        color,
    );
}

pub fn draw_arrow(
    canvas: &mut Canvas,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    head_length: i32,
    head_angle: f64,
    color: Color,
) {
    if head_length <= 0 || !head_angle.is_finite() {
        return;
    }

    draw_line(canvas, x0, y0, x1, y1, color);

    let angle = (y1 as f64 - y0 as f64)
        .atan2(x1 as f64 - x0 as f64);

    let left = angle + std::f64::consts::PI - head_angle;
    let right = angle + std::f64::consts::PI + head_angle;

    let lx = x1 as f64 + head_length as f64 * left.cos();
    let ly = y1 as f64 + head_length as f64 * left.sin();

    let rx = x1 as f64 + head_length as f64 * right.cos();
    let ry = y1 as f64 + head_length as f64 * right.sin();

    draw_line(canvas, x1, y1, lx.round() as i32, ly.round() as i32, color);
    draw_line(canvas, x1, y1, rx.round() as i32, ry.round() as i32, color);
}
