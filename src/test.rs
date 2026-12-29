
use std::io;
use crate::backend::drm::modeset::CrtcState;
use crate::models::pipeline::DisplayPipeline;
use std::time::{Duration, Instant};
use std::thread;
use drm::buffer::Buffer;
use drm::control::Device;
use backend::drm::{
    device::DrmCard,
    discovery::discover,
    pipeline_selector::selecting,
};
use backend::drm::buffer::{
    create_buffer,
    upload_canvas,
};

use backend::drm::modeset::{
    present,
    save_state,
    restore_state,
};
use renderer::{
    Canvas,
    Color
};

use renderer::*;
use std::f64::consts::{FRAC_PI_4, FRAC_PI_6, PI};


fn render_test_scene(canvas: &mut Canvas) {
    canvas.clear(Color::BLACK);

    // ========================================================
    // 1. POINTS
    // ========================================================

    draw_point(canvas, 100, 80, Color::WHITE);
    draw_thick_point(canvas, 160, 80, 8, Color::RED);
    draw_thick_point(canvas, 220, 80, 15, Color::GREEN);

    // ========================================================
    // 2. LINES
    // ========================================================

    draw_line(canvas, 80, 140, 380, 140, Color::GREEN);

    draw_dashed_line(
        canvas, 80, 170, 380, 170,
        15, 8, Color::BLUE,
    );

    draw_dotted_line(
        canvas, 80, 200, 380, 200,
        8, Color::WHITE,
    );

    draw_thick_line(
        canvas, 80, 230, 380, 270,
        8, Color::RED,
    );

    // ========================================================
    // 3. RECTANGLES
    // ========================================================

    draw_filled_rect(
        canvas, 80, 310, 150, 80, Color::RED,
    );

    draw_rounded_rect(
        canvas, 280, 310, 150, 80, 20, Color::GREEN,
    );

    draw_rect(
        canvas, 480, 310, 150, 80, Color::WHITE,
    );

    // ========================================================
    // 4. CIRCLES AND ELLIPSES
    // ========================================================

    draw_circle(canvas, 730, 350, 50, Color::WHITE);

    draw_filled_circle(
        canvas, 880, 350, 50, Color::BLUE,
    );

    draw_ellipse(
        canvas, 1050, 350, 80, 40, Color::GREEN,
    );

    draw_filled_ellipse(
        canvas, 1050, 470, 80, 40, Color::RED,
    );

    // ========================================================
    // 5. TRIANGLES
    // ========================================================

    draw_filled_triangle(
        canvas,
        80, 440,
        230, 440,
        155, 580,
        Color::BLUE,
    );

    draw_filled_triangle(
        canvas,
        280, 440,
        430, 550,
        280, 580,
        Color::GREEN,
    );

    // ========================================================
    // 6. POLYGONS
    // ========================================================

    draw_filled_polygon(
        canvas,
        &[
            (500, 440),
            (650, 440),
            (700, 550),
            (580, 600),
            (470, 520),
        ],
        Color::GREEN,
    );

    draw_polygon(
        canvas,
        &[
            (750, 440),
            (900, 440),
            (930, 550),
            (780, 600),
        ],
        Color::WHITE,
    );

    // ========================================================
    // 7. TRAPEZOID
    // ========================================================

    draw_filled_trapezoid(
        canvas,
        (980, 440),
        (1130, 440),
        (1180, 580),
        (930, 580),
        Color::RED,
    );

    // ========================================================
    // 8. REGULAR POLYGON / STAR / DIAMOND
    // ========================================================

    draw_regular_polygon(
        canvas, 150, 700, 60, 6, Color::BLUE,
    );

    draw_star(
        canvas, 350, 700, 70, 30, 5, Color::WHITE,
    );

    draw_diamond(
        canvas, 550, 700, 100, 130, Color::GREEN,
    );

    draw_parallelogram(
        canvas,
        &[
            (680, 650),
            (790, 650),
            (850, 740),
            (740, 740),
        ],
        Color::RED,
    );

    draw_filled_parallelogram(
        canvas,
        &[
            (900, 650),
            (1010, 650),
            (1070, 740),
            (960, 740),
        ],
        Color::BLUE,
    );

    // ========================================================
    // 9. ARC / PIE / CHORD
    // ========================================================

    draw_arc(
        canvas,
        150, 550,
        70,
        PI,
        PI * 2.0,
        Color::WHITE,
    );

    draw_pie(
        canvas,
        300, 550,
        65,
        0.0,
        PI * 1.5,
        Color::RED,
    );

    draw_chord(
        canvas,
        450, 550,
        65,
        0.0,
        PI,
        Color::GREEN,
    );

    // ========================================================
    // 10. BEZIER CURVES
    // ========================================================

    draw_quadratic_bezier(
        canvas,
        (650, 550),
        (750, 400),
        (850, 550),
        Color::WHITE,
    );

    draw_cubic_bezier(
        canvas,
        (650, 600),
        (750, 480),
        (850, 750),
        (950, 600),
        Color::GREEN,
    );

    // ========================================================
    // 11. CAPSULE / RING / CROSS / ARROW
    // ========================================================

    draw_capsule(
        canvas, 100, 620, 250, 620, 20, Color::BLUE,
    );

    draw_ring(
        canvas, 1050, 700, 65, 35, Color::BLUE,
    );

    draw_cross(
        canvas, 1170, 700, 100, 20, Color::WHITE,
    );

    draw_arrow(
        canvas,
        100, 760,
        300, 760,
        25,
        FRAC_PI_6,
        Color::RED,
    );

    // ========================================================
    // 12. ANTI-ALIASING
    // ========================================================

    draw_aa_line(
        canvas,
        400.0, 100.0,
        700.0, 200.0,
        5.0,
        Color::WHITE,
    );

    draw_aa_circle(
        canvas,
        850.0, 150.0,
        60.0,
        Color::GREEN,
    );

    // ========================================================
    // 13. GRADIENT
    // ========================================================

    draw_linear_gradient_rect(
        canvas,
        80, 780,
        300, 15,
        Color::RED,
        Color::BLUE,
        true,
    );

    // ========================================================
    // 14. PATTERN
    // ========================================================

    draw_pattern_rect(
        canvas,
        450, 80,
        180, 100,
        Pattern::Checkerboard {
            cell_size: 15,
            first: Color::WHITE,
            second: Color::BLACK,
        },
    );

    draw_pattern_rect(
        canvas,
        650, 80,
        180, 100,
        Pattern::HorizontalLines {
            spacing: 8,
            color: Color::GREEN,
            background: Color::BLACK,
        },
    );

    draw_pattern_rect(
        canvas,
        850, 80,
        180, 100,
        Pattern::Dots {
            spacing: 12,
            radius: 2,
            color: Color::WHITE,
            background: Color::BLACK,
        },
    );

    // ========================================================
    // 15. CLIPPING
    // ========================================================

    let clip = ClipRect {
        x: 900,
        y: 190,
        width: 200,
        height: 100,
    };

    draw_clipped_rect(
        canvas,
        clip,
        850, 160,
        300, 180,
        Color::BLUE,
    );

    // ========================================================
    // 16. STROKE
    // ========================================================

    draw_stroke_line(
        canvas,
        (80, 410),
        (400, 410),
        Stroke {
            width: 6.0,
            color: Color::WHITE,
            style: StrokeStyle::Solid,
        },
    );

    draw_stroke_line(
        canvas,
        (450, 410),
        (750, 410),
        Stroke {
            width: 4.0,
            color: Color::GREEN,
            style: StrokeStyle::Dashed {
                dash: 15,
                gap: 8,
            },
        },
    );

    draw_stroke_line(
        canvas,
        (800, 410),
        (1100, 410),
        Stroke {
            width: 3.0,
            color: Color::RED,
            style: StrokeStyle::Dotted {
                spacing: 10,
            },
        },
    );

    // ========================================================
    // 17. TRANSFORM
    // ========================================================

    let transform = Transform2D::identity()
        .then(&Transform2D::scale(1.5, 1.5))
        .then(&Transform2D::rotation(FRAC_PI_4))
        .then(&Transform2D::translation(600.0, 300.0));

    let original_points = [
        (-30.0, -30.0),
        (30.0, -30.0),
        (30.0, 30.0),
        (-30.0, 30.0),
    ];

    let transformed_points: Vec<(i32, i32)> =
        original_points
            .iter()
            .map(|&(x, y)| {
                let (tx, ty) = transform.transform_point(x, y);

                (tx.round() as i32, ty.round() as i32)
            })
            .collect();

    draw_filled_polygon(
        canvas,
        &transformed_points,
        Color::GREEN,
    );

    // ========================================================
    // 18. SURFACE COMPOSITING
    // ========================================================

    let mut window = Surface::new(220, 140);

    window.clear(Color::new(0, 100, 255, 255));

    window.set_position(800, 600);

    draw_filled_circle(
        window.canvas_mut(),
        110,
        70,
        45,
        Color::RED,
    );

    let mut popup = Surface::new(140, 90);

    popup.clear(Color::new(255, 0, 0, 180));

    popup.set_position(900, 650);
    popup.set_opacity(220);

    window.composite_onto(canvas);
    popup.composite_onto(canvas);
}

fn run_animation(
    card: &DrmCard,
    pipeline: &DisplayPipeline,
    previous_state: &CrtcState,
) -> Result<(), Box<dyn std::error::Error>> {

    let width = 1280u32;
    let height = 800u32;

    let mut canvas = Canvas::new(width, height);

    // ایجاد بافر DRM
    let mut buffer = create_buffer(card, width, height)?;

    // رسم فریم اولیه
    canvas.clear(Color::BLACK);

    draw_filled_circle(
        &mut canvas,
        100,
        400,
        40,
        Color::RED,
    );

    upload_canvas(card, &mut buffer, &canvas)?;

    // فعال کردن نمایش بافر
    let framebuffer = present(card, pipeline, &buffer)?;
let crtc = drm::control::crtc::Handle::from(
    std::num::NonZeroU32::new(pipeline.crtc_id).unwrap()
);

let crtc_info = card.get_crtc(crtc)?;

println!("Expected FB: {:?}", framebuffer);
println!("Active FB:   {:?}", crtc_info.framebuffer());
    let start = Instant::now();

    let radius = 40.0;
    let speed = 220.0; // pixels per second

    let range = width as f64 - radius * 2.0;

    // اجرای انیمیشن به مدت 10 ثانیه
    while start.elapsed() < Duration::from_secs(10) {
        let frame = start.elapsed().as_secs();

let color = if frame % 2 == 0 {
    Color::RED
} else {
    Color::BLUE
};

canvas.clear(color);

upload_canvas(
    card,
    &mut buffer,
    &canvas,
)?;

thread::sleep(Duration::from_millis(500));
    }

    // بازگرداندن وضعیت نمایشگر
    restore_state(card, previous_state)?;

    // آزادسازی Framebuffer
    card.destroy_framebuffer(framebuffer)?;

    Ok(())
}


