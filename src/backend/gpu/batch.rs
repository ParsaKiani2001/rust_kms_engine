use glow::HasContext;

const MAX_BATCH: usize = 4096;

#[repr(C)]
#[derive(
    Clone,
    Copy,
    Debug,
    bytemuck::Pod,
    bytemuck::Zeroable,
)]
pub struct ShapeInstance {
    pub rect: [f32; 4],
    pub color: [f32; 4],
    pub radius: f32,
}

pub struct GpuBatch {
    instances: Vec<ShapeInstance>,
    vao: glow::VertexArray,
    vbo: glow::Buffer,
}

impl GpuBatch {
    pub fn new(
        gl: &glow::Context,
    ) -> Result<Self, String> {
        unsafe {
            let vao = gl.create_vertex_array()?;
            let vbo = gl.create_buffer()?;

            gl.bind_vertex_array(Some(vao));

            gl.bind_buffer(
                glow::ARRAY_BUFFER,
                Some(vbo),
            );

            let stride =
                std::mem::size_of::<ShapeInstance>()
                as i32;

            gl.buffer_data_size(
                glow::ARRAY_BUFFER,
                stride * MAX_BATCH as i32,
                glow::DYNAMIC_DRAW,
            );

            // Rectangle
            gl.enable_vertex_attrib_array(0);

            gl.vertex_attrib_pointer_f32(
                0,
                4,
                glow::FLOAT,
                false,
                stride,
                0,
            );

            gl.vertex_attrib_divisor(0, 1);

            // Color
            gl.enable_vertex_attrib_array(1);

            gl.vertex_attrib_pointer_f32(
                1,
                4,
                glow::FLOAT,
                false,
                stride,
                16,
            );

            gl.vertex_attrib_divisor(1, 1);

            // Radius
            gl.enable_vertex_attrib_array(2);

            gl.vertex_attrib_pointer_f32(
                2,
                1,
                glow::FLOAT,
                false,
                stride,
                32,
            );

            gl.vertex_attrib_divisor(2, 1);

            gl.bind_vertex_array(None);

            Ok(Self {
                instances: Vec::with_capacity(MAX_BATCH),
                vao,
                vbo,
            })
        }
    }

    #[inline]
    pub fn draw(
        &mut self,
        rect: [f32; 4],
        color: [f32; 4],
        radius: f32,
    ) {
        self.instances.push(ShapeInstance {
            rect,
            color,
            radius,
        });
    }

    #[inline]
    pub fn fill_rect(
        &mut self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        color: [f32; 4],
    ) {
        self.draw(
            [x, y, width, height],
            color,
            0.0,
        );
    }

    #[inline]
    pub fn fill_circle(
        &mut self,
        cx: f32,
        cy: f32,
        radius: f32,
        color: [f32; 4],
    ) {
        self.draw(
            [
                cx - radius,
                cy - radius,
                radius * 2.0,
                radius * 2.0,
            ],
            color,
            radius,
        );
    }

    pub fn flush(
        &mut self,
        gl: &glow::Context,
    ) -> usize {
        if self.instances.is_empty() {
            return 0;
        }

        let mut draw_calls = 0;

        unsafe {
            gl.bind_vertex_array(Some(self.vao));

            gl.bind_buffer(
                glow::ARRAY_BUFFER,
                Some(self.vbo),
            );

            for chunk in self.instances.chunks(MAX_BATCH) {
                let bytes: &[u8] =
                    bytemuck::cast_slice(chunk);

                gl.buffer_sub_data_u8_slice(
                    glow::ARRAY_BUFFER,
                    0,
                    bytes,
                );

                gl.draw_arrays_instanced(
                    glow::TRIANGLES,
                    0,
                    6,
                    chunk.len() as i32,
                );

                draw_calls += 1;
            }

            gl.bind_vertex_array(None);
        }

        self.instances.clear();

        draw_calls
    }

    pub fn destroy(self, gl: &glow::Context) {
        unsafe {
            gl.delete_buffer(self.vbo);
            gl.delete_vertex_array(self.vao);
        }
    }
}