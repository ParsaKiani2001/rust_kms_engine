mod desktop_benchmark;
mod models;
mod backend;
mod renderer;
mod engine;
mod gpu_desktop;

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
if std::env::var_os("KMS_GPU").is_some() {
    return backend::gpu::GpuRenderer::run(
        &card,
        &pipeline,
        width,
        height,
        move |batch, time| {
            gpu_desktop::draw(
                batch,
                time,
                width as f32,
                height as f32,
            );
        },
    );
}
    let engine = Engine::new(
        card,
        &pipeline,
        width,
        height,
    )?;
if std::env::var_os("KMS_DESKTOP").is_some() {
    let mut desktop =
        desktop_benchmark::DesktopBenchmark::new();

    return engine.run(move |frame| {
        desktop.draw(frame.canvas_mut());
    });
}

    engine.run(move |canvas| {
        let mut rng = rand::rng();

        canvas.clear(Color::BLACK);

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
    })
}