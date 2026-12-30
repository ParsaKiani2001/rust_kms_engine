use glow::HasContext;

use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        Ordering,
    },
};

use std::time::Instant;

use crate::backend::drm::device::DrmCard;

use crate::models::pipeline::DisplayPipeline;

use super::{
    batch::GpuBatch,
    device::GpuDevice,
    presenter::GpuPresenter,
    shader::create_program,
};

pub struct GpuRenderer;

impl GpuRenderer {
    pub fn run<F>(
        card: &DrmCard,
        pipeline: &DisplayPipeline,
        width: u32,
        height: u32,
        mut draw: F,
    ) -> Result<(), Box<dyn std::error::Error>>
    where
        F: FnMut(&mut GpuBatch, f32),
    {
        let gpu = GpuDevice::new(
            card,
            width,
            height,
        )?;

        let mut presenter = GpuPresenter::new(
            card,
            &gpu,
            pipeline,
        )?;

        let gl = &gpu.gl;

        let program = create_program(gl)?;

        let mut batch = GpuBatch::new(gl)?;

        unsafe {
            gl.use_program(Some(program));

            let resolution =
                gl.get_uniform_location(
                    program,
                    "u_resolution",
                );

            gl.uniform_2_f32(
                resolution.as_ref(),
                width as f32,
                height as f32,
            );

            gl.clear_color(
                0.035,
                0.065,
                0.12,
                1.0,
            );
        }

        let running =
            Arc::new(AtomicBool::new(true));

        let stop = running.clone();

        ctrlc::set_handler(move || {
            stop.store(false, Ordering::Relaxed);
        })?;

        let started = Instant::now();

        let mut last_report = Instant::now();

        let mut frames = 0u64;
        let mut draw_calls = 0usize;

        let mut submit_ms = 0.0;
        let mut present_ms = 0.0;

        println!("GPU Renderer started");
        println!("Press Ctrl+C to exit");

        let result:
            Result<(), Box<dyn std::error::Error>> =
            loop {
                if !running.load(Ordering::Relaxed) {
                    break Ok(());
                }

                let time =
                    started.elapsed().as_secs_f32();

                let start = Instant::now();

                unsafe {
                    gl.clear(glow::COLOR_BUFFER_BIT);
                }

                draw(&mut batch, time);

                draw_calls += batch.flush(gl);

                submit_ms +=
                    start.elapsed().as_secs_f64()
                    * 1000.0;

                let start = Instant::now();

                if let Err(error) = presenter.present() {
                    break Err(error);
                }

                present_ms +=
                    start.elapsed().as_secs_f64()
                    * 1000.0;

                frames += 1;

                let elapsed =
                    last_report.elapsed().as_secs_f64();

                if elapsed >= 1.0 {
                    let count = frames as f64;

                    println!("--------------------------");

                    println!(
                        "GPU FPS     : {:.2}",
                        count / elapsed
                    );

                    println!(
                        "Frame Time  : {:.3} ms",
                        elapsed * 1000.0 / count
                    );

                    println!(
                        "CPU Submit  : {:.3} ms",
                        submit_ms / count
                    );

                    println!(
                        "Present     : {:.3} ms",
                        present_ms / count
                    );

                    println!(
                        "Draw Calls  : {:.2}",
                        draw_calls as f64 / count
                    );

                    frames = 0;
                    draw_calls = 0;

                    submit_ms = 0.0;
                    present_ms = 0.0;

                    last_report = Instant::now();
                }
            };

        batch.destroy(gl);

        unsafe {
            gl.use_program(None);
            gl.delete_program(program);
        }

        result
    }
}