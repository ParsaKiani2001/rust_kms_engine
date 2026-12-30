pub mod color;
pub mod canvas;
pub mod shapes;
pub mod advanced;
pub mod transform;
pub mod surface;
pub mod image;
pub mod text;
pub mod render_queue;
pub mod line_renderer;
pub mod pipeline;
pub mod simd;

pub use text::Font;
pub use image::Image;
pub use color::Color;
pub use canvas::Canvas;

pub use shapes::*;

pub use advanced::{
    ClipRect,
    Pattern,
    Stroke,
    StrokeStyle,
    draw_aa_line,
    draw_aa_circle,
    draw_clipped_point,
    draw_clipped_rect,
    draw_linear_gradient_rect,
    draw_pattern_rect,
    draw_stroke_line,
};

pub use transform::Transform2D;
pub use surface::Surface;