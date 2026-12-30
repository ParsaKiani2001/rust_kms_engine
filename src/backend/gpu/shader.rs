use glow::HasContext;

const VERTEX: &str =
    include_str!("shaders/batch.vert");

const FRAGMENT: &str =
    include_str!("shaders/batch.frag");

pub fn create_program(
    gl: &glow::Context,
) -> Result<glow::Program, String> {
    unsafe {
        let program = gl.create_program()?;

        for (kind, source) in [
            (glow::VERTEX_SHADER, VERTEX),
            (glow::FRAGMENT_SHADER, FRAGMENT),
        ] {
            let shader = match gl.create_shader(kind) {
                Ok(shader) => shader,
                Err(error) => {
                    gl.delete_program(program);
                    return Err(error);
                }
            };

            gl.shader_source(shader, source);
            gl.compile_shader(shader);

            if !gl.get_shader_compile_status(shader) {
                let error =
                    gl.get_shader_info_log(shader);

                gl.delete_shader(shader);
                gl.delete_program(program);

                return Err(error);
            }

            gl.attach_shader(program, shader);
            gl.delete_shader(shader);
        }

        gl.link_program(program);

        if !gl.get_program_link_status(program) {
            let error =
                gl.get_program_info_log(program);

            gl.delete_program(program);

            return Err(error);
        }

        Ok(program)
    }
}