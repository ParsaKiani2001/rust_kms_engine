use crate::renderer::canvas::Canvas;
use crate::renderer::color::Color;
use crate::renderer::render_queue::RenderQueue;
use crate::renderer::line_renderer::LineRenderer;

#[derive(Clone, Copy, PartialEq, Eq)]
enum BatchType {
    None,
    Rectangles,
    Lines,
}

pub struct RenderPipeline {
    rectangles: RenderQueue,
    lines: LineRenderer,
}

impl RenderPipeline {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            rectangles: RenderQueue::new(width, height),
            lines: LineRenderer::new(width, height),
        }
    }

    pub fn begin<'a>(
        &'a mut self,
        canvas: &'a mut Canvas,
    ) -> Frame<'a> {
        Frame {
            canvas,
            pipeline: self,
            batch: BatchType::None,
            culled: 0,
        }
    }
}

pub struct Frame<'a> {
    canvas: &'a mut Canvas,
    pipeline: &'a mut RenderPipeline,
    batch: BatchType,
    culled: usize,
}

impl Frame<'_> {
    #[inline]
    fn flush(&mut self) {
        match self.batch {
            BatchType::Rectangles => {
                self.culled += self
                    .pipeline
                    .rectangles
                    .flush(self.canvas);
            }

            BatchType::Lines => {
                self.canvas.flush_lines(
                    &mut self.pipeline.lines,
                );
            }

            BatchType::None => {}
        }

        self.batch = BatchType::None;
    }

    #[inline]
pub fn blend_rect(
    &mut self,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    color: Color,
) {
    self.flush();

    self.canvas.blend_rect(
        x,
        y,
        width,
        height,
        color,
    );
}

    #[inline]
    fn switch_batch(&mut self, next: BatchType) {
        if self.batch != next {
            self.flush();
            self.batch = next;
        }
    }

    #[inline]
    pub fn clear(&mut self, color: Color) {
        self.flush();
        self.canvas.clear(color);
    }

    #[inline]
    pub fn fill_rect(
        &mut self,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        color: Color,
    ) {
        self.switch_batch(BatchType::Rectangles);

        self.pipeline.rectangles.fill_rect(
            x, y,
            width, height,
            color,
        );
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
        self.switch_batch(BatchType::Lines);

        self.pipeline.lines.draw_line(
            x0, y0,
            x1, y1,
            color,
        );
    }

    #[inline]
    pub fn fill_circle(
        &mut self,
        cx: i32,
        cy: i32,
        radius: i32,
        color: Color,
    ) {
        self.flush();

        self.canvas.fill_circle(
            cx, cy,
            radius,
            color,
        );
    }

    #[inline]
    pub fn width(&self) -> u32 {
        self.canvas.width()
    }

    #[inline]
    pub fn height(&self) -> u32 {
        self.canvas.height()
    }

    pub fn canvas_mut(&mut self) -> &mut Canvas {
        self.flush();
        self.canvas
    }

    pub(crate) fn finish(mut self) -> usize {
        self.flush();
        self.culled
    }
}