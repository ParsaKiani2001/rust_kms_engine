use std::ops::{Deref, DerefMut};

use crate::backend::drm::device::DrmCard;
use crate::backend::drm::presenter::Presenter;

use crate::models::pipeline::DisplayPipeline;
use crate::renderer::canvas::Canvas;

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