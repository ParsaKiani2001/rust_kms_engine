/*mod models;
mod backend;
mod renderer;
mod engine;

use renderer::Font;
use renderer::Image;
use drm::Device;
use backend::drm::{device::DrmCard,discovery::discover,};
use std::{thread, time::Duration};
use engine::Engine;
use renderer::color::Color;
use crate::renderer::Surface;
use crate::renderer::Transform2D;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let font = Font::load("assets/fonts/Vazir.ttf")?;

    println!("Font loaded!");
    println!("Units per EM: {}", font.units_per_em());
    println!("Glyph count: {}", font.glyph_count());
    let card = DrmCard::open("/dev/dri/card0")?;
    card.set_client_capability(drm::ClientCapability::UniversalPlanes,true,)?;
    card.set_client_capability(drm::ClientCapability::Atomic,true,)?;
    println!("Atomic KMS enabled.");
    let info = discover(&card)?;
    let pipeline = backend::drm::pipeline_selector::selecting(&info)?;
    let width = 1280;
    let height = 800;
    println!("Resolution: {}x{}", width, height);
    let mut engine = Engine::new(card,&pipeline,width,height,)?;
    {
        let mut canvas = engine.canvas_mut();
        canvas.clear(Color::RED);
    }
    println!("Red presented");
    thread::sleep(Duration::from_secs(1));
    {
        let mut canvas = engine.canvas_mut();
        canvas.clear(Color::BLUE);
    }
thread::sleep(Duration::from_secs(1));

    {
    let mut canvas = engine.canvas_mut();

    canvas.clear(Color::BLACK);
}

thread::sleep(Duration::from_secs(1));

{
    let mut canvas = engine.canvas_mut();

    for y in 100..150 {
        for x in 100..200 {
            canvas.set_pixel(x, y, Color::RED);
        }
    }
}

thread::sleep(Duration::from_secs(1));

{
    let mut canvas = engine.canvas_mut();

    for y in 300..350 {
        for x in 400..500 {
            canvas.set_pixel(x, y, Color::BLUE);
        }
    }
}
    println!("Blue presented");
    thread::sleep(Duration::from_secs(1));
    {
    let mut canvas = engine.canvas_mut();

    canvas.clear(Color::BLACK);
}

thread::sleep(Duration::from_secs(1));
{
    let mut canvas = engine.canvas_mut();

    for y in 100..150 {
        for x in 100..200 {
            canvas.set_pixel(x, y, Color::RED);
        }
    }

    for y in 300..350 {
        for x in 400..500 {
            canvas.set_pixel(x, y, Color::BLUE);
        }
    }

    for y in 500..550 {
        for x in 700..750 {
            canvas.set_pixel(x, y, Color::GREEN);
        }
    }

    println!("Dirty Regions: {:?}", canvas.dirty_regions());
}
thread::sleep(Duration::from_secs(1));

{
    let mut canvas = engine.canvas_mut();

    canvas.clear(Color::BLACK);

    canvas.fill_rect(
        100, 100,
        200, 100,
        Color::RED,
    );

    canvas.draw_rect(
        400, 100,
        200, 100,
        Color::BLUE,
    );

    canvas.fill_circle(
        800, 300,
        80,
        Color::GREEN,
    );

    canvas.draw_circle(
        1050, 300,
        80,
        Color::WHITE,
    );

    println!("Dirty Regions: {:?}", canvas.dirty_regions());
}
thread::sleep(Duration::from_secs(1));

{
    let mut canvas = engine.canvas_mut();

    canvas.fill_triangle(
        100, 400,
        200, 250,
        300, 400,
        Color::GREEN,
    );

    canvas.draw_triangle(
        400, 400,
        500, 250,
        600, 400,
        Color::WHITE,
    );

    println!("Dirty Regions: {:?}", canvas.dirty_regions());
}
thread::sleep(Duration::from_secs(1));

{
    let mut canvas = engine.canvas_mut();

    canvas.clear(Color::BLACK);

    canvas.draw_ellipse(
        200, 200, 100, 50, Color::WHITE,
    );

    canvas.fill_ellipse(
        500, 200, 100, 50, Color::GREEN,
    );

    canvas.draw_rounded_rect(
        700, 100, 200, 120, 25, Color::BLUE,
    );

    let polygon = [
        (100, 400),
        (200, 300),
        (300, 400),
        (250, 500),
        (150, 500),
    ];

    canvas.fill_polygon(&polygon, Color::RED);

    println!("{:?}", canvas.dirty_regions());
}
thread::sleep(Duration::from_secs(1));

{
    let mut canvas = engine.canvas_mut();

    canvas.clear(Color::BLACK);

    canvas.draw_quadratic_bezier(
        (50, 200),
        (150, 50),
        (300, 200),
        Color::WHITE,
    );

    canvas.draw_cubic_bezier(
        (350, 200),
        (400, 50),
        (500, 300),
        (600, 150),
        Color::GREEN,
    );

    canvas.draw_arc(
        750, 150, 80,
        0.0, 180.0,
        Color::RED,
    );

    canvas.draw_pie(
        950, 150, 80,
        0.0, 120.0,
        Color::BLUE,
    );

    canvas.draw_ring(
        200, 450, 80, 40,
        Color::WHITE,
    );

    canvas.draw_capsule(
        400, 400,
        550, 400,
        35,
        Color::GREEN,
    );

    canvas.draw_cross(
        700, 400,
        50, 8,
        Color::RED,
    );

    canvas.draw_arrow(
        850, 400,
        1050, 400,
        30, 0.5,
        Color::WHITE,
    );
}

thread::sleep(Duration::from_secs(1));

{
    let mut canvas = engine.canvas_mut();

    canvas.clear(Color::BLACK);

    let transform = Transform2D::translation(200.0, 100.0)
        .then(&Transform2D::rotation(0.5));

    canvas.fill_transformed_rect(
        &transform,
        0.0,
        0.0,
        150.0,
        100.0,
        Color::RED,
    );

    canvas.draw_transformed_rect(
        &transform,
        200.0,
        0.0,
        150.0,
        100.0,
        Color::BLUE,
    );

    canvas.draw_transformed_line(
        &transform,
        (0.0, 150.0),
        (300.0, 150.0),
        Color::WHITE,
    );
}
thread::sleep(Duration::from_secs(1));
{
    let mut canvas = engine.canvas_mut();

    let mut surface = Surface::new(200, 150);

    surface.clear(Color::RED);

    surface.set_position(300, 250);
    surface.set_opacity(128);

    canvas.draw_surface(&surface);
}
    thread::sleep(Duration::from_secs(1));
{
    let mut canvas = engine.canvas_mut();
    canvas.clear(Color::BLACK);
}

thread::sleep(Duration::from_secs(1));

// حالا فقط تغییرات Clip را آزمایش کن
{
    let mut canvas = engine.canvas_mut();

    canvas.clear_dirty();

    canvas.with_clip(200, 150, 300, 200, |canvas| {
        canvas.fill_rect(
            100, 100,
            500, 300,
            Color::RED,
        );
    });

    println!("Clip: {:?}", canvas.clip_rect());
    println!("Dirty: {:?}", canvas.dirty_regions());
}

thread::sleep(Duration::from_secs(1));
{
    let mut canvas = engine.canvas_mut();
    canvas.clear(Color::BLACK);
}

thread::sleep(Duration::from_secs(1));

{
    let mut canvas = engine.canvas_mut();

    canvas.clear_dirty();

    canvas.with_clip(200, 150, 300, 200, |canvas| {
        canvas.fill_rect(
            300, 400,
            500, 300,
            Color::GREEN,
        );
    });

    println!("Clip: {:?}", canvas.clip_rect());
    println!("Dirty: {:?}", canvas.dirty_regions());
}
thread::sleep(Duration::from_secs(1));
let image = Image::load("assets/test.png")?;

println!(
    "Image loaded: {}x{}",
    image.width(),
    image.height()
);

{
    let mut canvas = engine.canvas_mut();

    canvas.clear(Color::BLACK);

    canvas.draw_image(100, 100, &image);
}
thread::sleep(Duration::from_secs(1));

{
    let mut canvas = engine.canvas_mut();

    canvas.clear(Color::BLACK);

    // نمایش کامل تصویر
    canvas.draw_image(50, 50, &image);

    // نمایش یک چهارم تصویر با اندازه بزرگ‌تر
    canvas.draw_image_region(
        500,
        100,
        400,
        300,
        &image,
        0,
        0,
        image.width() / 2,
        image.height() / 2,
    );
}
thread::sleep(Duration::from_secs(1));

{
    let mut canvas = engine.canvas_mut();

    canvas.clear(Color::BLACK);

    // Nearest Neighbor
    canvas.draw_image_scaled(
        50, 50, 300, 300, &image,
    );

    // Bilinear
    canvas.draw_image_scaled_bilinear(
        400, 50, 300, 300, &image,
    );
}
thread::sleep(Duration::from_secs(1));

{
    let mut canvas = engine.canvas_mut();

    canvas.clear(Color::BLACK);
canvas.draw_text(
    &font,
    "سلام دنیا",
    100,
    100,
    40.0,
    renderer::Color::new(255, 255, 255, 255),
);
canvas.draw_text(
    &font,
    "Hellow wo",
    300,
    300,
    40.0,
    renderer::Color::new(255, 255, 255, 255),
);
canvas.draw_text(
    &font,
    "سلام Parsa، نسخه 2.5 منتشر شد!",
    400,
    400,
    40.0,
    renderer::Color::new(255, 255, 255, 255),
);
}
    println!("Engine presented successfully.");
    println!("Press Enter to exit.");
    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;
    Ok(())
}*/

mod models;
mod backend;
mod renderer;
mod engine;

use std::time::Instant;

use drm::Device;
use rand::RngExt;

use backend::drm::{
    device::DrmCard,
    discovery::discover,
};

use engine::Engine;
use renderer::color::Color;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let card = DrmCard::open("/dev/dri/card0")?;

    card.set_client_capability(
        drm::ClientCapability::UniversalPlanes,
        true,
    )?;

    card.set_client_capability(
        drm::ClientCapability::Atomic,
        true,
    )?;

    let info = discover(&card)?;

    let pipeline =
        backend::drm::pipeline_selector::selecting(&info)?;

    let width = 1280;
    let height = 800;

    let mut engine =
        Engine::new(card, &pipeline, width, height)?;

    let mut rng = rand::rng();

    let mut frames = 0u64;
    let mut last_report = Instant::now();

    let mut clear_ms = 0.0;
    let mut rect_ms = 0.0;
    let mut circle_ms = 0.0;
    let mut line_ms = 0.0;
    let mut present_ms = 0.0;

    println!("Engine initialized.");
    println!("Resolution: {}x{}", width, height);
    println!("Stress Test: 30,000 primitives/frame");

    loop {
        let mut canvas = engine.canvas_mut();

        // CLEAR
        let start = Instant::now();

        canvas.clear(Color::new(5, 5, 10, 255));

        clear_ms += start.elapsed().as_secs_f64() * 1000.0;

        // RECTANGLES
        let start = Instant::now();

        for _ in 0..10_000 {
            canvas.fill_rect(
                rng.random_range(0..width as i32),
                rng.random_range(0..height as i32),
                rng.random_range(10..200),
                rng.random_range(10..150),
                Color::new(
                    rng.random_range(0..=255),
                    rng.random_range(0..=255),
                    rng.random_range(0..=255),
                    255,
                ),
            );
        }

        rect_ms += start.elapsed().as_secs_f64() * 1000.0;

        // CIRCLES
        let start = Instant::now();

        for _ in 0..5_000 {
            canvas.fill_circle(
                rng.random_range(0..width as i32),
                rng.random_range(0..height as i32),
                rng.random_range(5..60),
                Color::new(
                    rng.random_range(0..=255),
                    rng.random_range(0..=255),
                    rng.random_range(0..=255),
                    255,
                ),
            );
        }

        circle_ms += start.elapsed().as_secs_f64() * 1000.0;

        // LINES
        let start = Instant::now();

        for _ in 0..15_000 {
            canvas.draw_line(
                rng.random_range(0..width as i32),
                rng.random_range(0..height as i32),
                rng.random_range(0..width as i32),
                rng.random_range(0..height as i32),
                Color::new(
                    rng.random_range(0..=255),
                    rng.random_range(0..=255),
                    rng.random_range(0..=255),
                    255,
                ),
            );
        }

        line_ms += start.elapsed().as_secs_f64() * 1000.0;

        // AUTO PRESENT
        let start = Instant::now();

        drop(canvas);

        present_ms += start.elapsed().as_secs_f64() * 1000.0;

        frames += 1;

        let elapsed = last_report.elapsed().as_secs_f64();

        if elapsed >= 1.0 {
            let count = frames as f64;

            println!("----------------------------------");
            println!("FPS         : {:.2}", count / elapsed);
            println!("Frame Time  : {:.2} ms", elapsed * 1000.0 / count);
            println!("Clear       : {:.2} ms", clear_ms / count);
            println!("Rectangles  : {:.2} ms", rect_ms / count);
            println!("Circles     : {:.2} ms", circle_ms / count);
            println!("Lines       : {:.2} ms", line_ms / count);
            println!("Present     : {:.2} ms", present_ms / count);
            println!("Draw/sec    : {:.0}", count * 30_000.0 / elapsed);
            println!("----------------------------------");

            frames = 0;
            clear_ms = 0.0;
            rect_ms = 0.0;
            circle_ms = 0.0;
            line_ms = 0.0;
            present_ms = 0.0;

            last_report = Instant::now();
        }
    }
}