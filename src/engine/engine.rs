use std::ops::{Deref, DerefMut};

use crate::backend::drm::device::DrmCard;
use crate::backend::drm::presenter::Presenter;

use crate::models::pipeline::DisplayPipeline;
use crate::renderer::canvas::Canvas;
use crate::renderer::pipeline::{
    Frame,
    RenderPipeline,
};

pub struct Engine {
    canvas: Canvas,
    presenter: Presenter,
}

pub struct CanvasGuard<'a> {
    canvas: &'a mut Canvas,
    presenter: &'a mut Presenter,
}

impl Engine {
    pub fn new(
        card: DrmCard,
        pipeline: &DisplayPipeline,
        width: u32,
        height: u32,
    ) -> Result<Self, Box<dyn std::error::Error>> {
crate::renderer::simd::initialize();
        let canvas = Canvas::new(width, height);

        let presenter = Presenter::new(
            card,
            pipeline,
            width,
            height,
        )?;

        Ok(Self {
            canvas,
            presenter,
        })
    }

    pub fn canvas(&self) -> &Canvas {
        &self.canvas
    }

    pub fn canvas_mut(&mut self) -> CanvasGuard<'_> {
        CanvasGuard {
            canvas: &mut self.canvas,
            presenter: &mut self.presenter,
        }
    }

    pub fn present(&mut self) -> Result<(), Box<dyn std::error::Error>> {

    if !self.canvas.is_dirty() {
        return Ok(());
    }

    self.presenter.present(
        &self.canvas,
        self.canvas.dirty_regions(),
    )?;

    self.canvas.clear_dirty();

    Ok(())
}

    pub fn dimensions(&self) -> (u32, u32) {
        (self.canvas.width(), self.canvas.height())
    }
}

impl Deref for CanvasGuard<'_> {
    type Target = Canvas;

    fn deref(&self) -> &Self::Target {
        self.canvas
    }
}

impl DerefMut for CanvasGuard<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.canvas
    }
}

impl Drop for CanvasGuard<'_> {
     fn drop(&mut self) {

        if !self.canvas.is_dirty() {
            return;
        }

        let regions = self.canvas.dirty_regions();

        match self.presenter.present(self.canvas, regions) {
            Ok(()) => {
                self.canvas.clear_dirty();
            }

            Err(error) => {
                eprintln!("Auto Present failed: {}", error);
            }
        }
    }
}


use std::sync::mpsc::sync_channel;
use std::thread;
use std::time::Instant;

pub struct FrameStats {
    pub clear_ms: f64,
    pub rect_ms: f64,
    pub circle_ms: f64,
    pub line_ms: f64,
    pub skipped_rects: usize,
}

impl Engine {
    pub fn run_parallel<F, R>(
        self,
        setup: F,
    ) -> Result<(), Box<dyn std::error::Error>>
    where
        F: FnOnce() -> R + Send + 'static,
        R: FnMut(&mut Canvas) -> FrameStats + 'static,
    {
        let Engine {
            canvas,
            mut presenter,
        } = self;

        let width = canvas.width();
        let height = canvas.height();

        let second_canvas = Canvas::new(width, height);

        let (free_tx, free_rx) =
            sync_channel::<Canvas>(2);

        let (ready_tx, ready_rx) =
            sync_channel::<(Canvas, FrameStats)>(1);

        free_tx.send(canvas)
            .map_err(|_| "Canvas initialization failed")?;

        free_tx.send(second_canvas)
            .map_err(|_| "Canvas initialization failed")?;

        let worker = thread::Builder::new()
            .name("kms-render-worker".into())
            .spawn(move || {
                let mut render = setup();

                while let Ok(mut canvas) = free_rx.recv() {
                    let stats = render(&mut canvas);

                    if ready_tx.send((canvas, stats)).is_err() {
                        break;
                    }
                }
            })?;

        let mut frames = 0u64;
        let mut last_report = Instant::now();

        let mut clear_ms = 0.0;
        let mut rect_ms = 0.0;
        let mut circle_ms = 0.0;
        let mut line_ms = 0.0;
        let mut present_ms = 0.0;
        let mut wait_ms = 0.0;

        let mut skipped_rects = 0usize;

        let result: Result<(), Box<dyn std::error::Error>> =
            loop {
                let wait_start = Instant::now();

                let (mut canvas, stats) =
                    match ready_rx.recv() {
                        Ok(frame) => frame,
                        Err(_) => {
                            break Err(
                                "Render worker disconnected".into()
                            );
                        }
                    };

                wait_ms +=
                    wait_start.elapsed().as_secs_f64()
                    * 1000.0;

                let present_start = Instant::now();

                if let Err(error) = presenter.present(
                    &canvas,
                    canvas.dirty_regions(),
                ) {
                    break Err(error);
                }

                present_ms +=
                    present_start.elapsed().as_secs_f64()
                    * 1000.0;

                canvas.clear_dirty();

                if free_tx.send(canvas).is_err() {
                    break Err(
                        "Failed to return canvas".into()
                    );
                }

                clear_ms += stats.clear_ms;
                rect_ms += stats.rect_ms;
                circle_ms += stats.circle_ms;
                line_ms += stats.line_ms;

                skipped_rects += stats.skipped_rects;

                frames += 1;

                let elapsed =
                    last_report.elapsed().as_secs_f64();

                if elapsed >= 1.0 {
                    let count = frames as f64;

                    println!("----------------------------------");

                    println!(
                        "FPS         : {:.2}",
                        count / elapsed
                    );

                    println!(
                        "Frame Time  : {:.2} ms",
                        elapsed * 1000.0 / count
                    );

                    println!(
                        "Clear       : {:.2} ms",
                        clear_ms / count
                    );

                    println!(
                        "Rectangles  : {:.2} ms",
                        rect_ms / count
                    );

                    println!(
                        "Circles     : {:.2} ms",
                        circle_ms / count
                    );

                    println!(
                        "Lines       : {:.2} ms",
                        line_ms / count
                    );

                    println!(
                        "Render      : {:.2} ms",
                        (
                            clear_ms
                            + rect_ms
                            + circle_ms
                            + line_ms
                        ) / count
                    );

                    println!(
                        "Present     : {:.2} ms",
                        present_ms / count
                    );

                    println!(
                        "Wait Render : {:.2} ms",
                        wait_ms / count
                    );

                    println!(
                        "Culled Rects: {:.0} / 10000",
                        skipped_rects as f64 / count
                    );

                    println!(
                        "Draw/sec    : {:.0}",
                        count * 30_000.0 / elapsed
                    );

                    println!("----------------------------------");

                    frames = 0;
                    clear_ms = 0.0;
                    rect_ms = 0.0;
                    circle_ms = 0.0;
                    line_ms = 0.0;
                    present_ms = 0.0;
                    wait_ms = 0.0;
                    skipped_rects = 0;

                    last_report = Instant::now();
                }
            };

        drop(free_tx);
        drop(ready_rx);

        if worker.join().is_err() {
            return Err("Render worker panicked".into());
        }

        result
    }
}

impl Engine {
    pub fn run<F>(
        self,
        mut draw: F,
    ) -> Result<(), Box<dyn std::error::Error>>
    where
        F: FnMut(&mut Frame<'_>) + Send + 'static,
    {
        let (width, height) = self.dimensions();

        self.run_parallel(move || {
            let mut pipeline =
                RenderPipeline::new(width, height);

            move |canvas: &mut Canvas| {
                let start = Instant::now();

                let mut frame =
                    pipeline.begin(canvas);

                draw(&mut frame);

                let skipped_rects = frame.finish();

                let render_ms =
                    start.elapsed().as_secs_f64()
                    * 1000.0;

                FrameStats {
                    clear_ms: 0.0,
                    rect_ms: 0.0,
                    circle_ms: 0.0,
                    line_ms: render_ms,
                    skipped_rects,
                }
            }
        })
    }
}