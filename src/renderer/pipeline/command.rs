use crate::renderer::color::Color;

#[derive(Clone, Copy)]
pub enum RenderCommand {
    Clear {
        color: Color,
    },

    FillRect {
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        color: Color,
    },

    FillCircle {
        cx: i32,
        cy: i32,
        radius: i32,
        color: Color,
    },

    DrawLine {
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        color: Color,
    },
}