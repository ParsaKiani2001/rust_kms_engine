use glow::HasContext;

use std::ffi::{CString, c_void};
use std::fs::OpenOptions;
use std::os::fd::AsRawFd;
use std::ptr;

type Handle = *mut c_void;

#[link(name = "gbm")]
unsafe extern "C" {
    fn gbm_create_device(fd: i32) -> Handle;
    fn gbm_device_destroy(device: Handle);
}

#[link(name = "EGL")]
unsafe extern "C" {
    fn eglGetPlatformDisplay(
        platform: u32,
        native: Handle,
        attrs: *const isize,
    ) -> Handle;

    fn eglInitialize(
        display: Handle,
        major: *mut i32,
        minor: *mut i32,
    ) -> u32;

    fn eglBindAPI(api: u32) -> u32;

    fn eglChooseConfig(
        display: Handle,
        attrs: *const i32,
        config: *mut Handle,
        count: i32,
        found: *mut i32,
    ) -> u32;

    fn eglCreateContext(
        display: Handle,
        config: Handle,
        share: Handle,
        attrs: *const i32,
    ) -> Handle;

    fn eglMakeCurrent(
        display: Handle,
        draw: Handle,
        read: Handle,
        context: Handle,
    ) -> u32;

    fn eglGetProcAddress(
        name: *const std::ffi::c_char,
    ) -> *const c_void;

    fn eglDestroyContext(
        display: Handle,
        context: Handle,
    ) -> u32;

    fn eglTerminate(display: Handle) -> u32;

    fn eglGetError() -> u32;
}

const WIDTH: i32 = 1280;
const HEIGHT: i32 = 800;

const VERTEX: &str = include_str!(
    "../src/backend/gpu/shaders/shape.vert"
);

const FRAGMENT: &str = include_str!(
    "../src/backend/gpu/shaders/shape.frag"
);

fn create_program(
    gl: &glow::Context,
) -> Result<glow::Program, String> {
    unsafe {
        let program = gl.create_program()?;

        for (kind, source) in [
            (glow::VERTEX_SHADER, VERTEX),
            (glow::FRAGMENT_SHADER, FRAGMENT),
        ] {
            let shader = gl.create_shader(kind)?;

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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let device = OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/dri/renderD128")?;

    unsafe {
        let gbm = gbm_create_device(
            device.as_raw_fd()
        );

        assert!(!gbm.is_null(), "GBM failed");

        let display = eglGetPlatformDisplay(
            0x31D7,
            gbm,
            ptr::null(),
        );

        assert!(!display.is_null());

        let mut major = 0;
        let mut minor = 0;

        assert_ne!(
            eglInitialize(
                display,
                &mut major,
                &mut minor
            ),
            0,
            "EGL init: {:#x}",
            eglGetError()
        );

        assert_ne!(eglBindAPI(0x30A0), 0);

        let attrs = [
            0x3033, 0,
            0x3040, 0x0040,
            0x3024, 8,
            0x3023, 8,
            0x3022, 8,
            0x3038,
        ];

        let mut config = ptr::null_mut();
        let mut count = 0;

        assert_ne!(
            eglChooseConfig(
                display,
                attrs.as_ptr(),
                &mut config,
                1,
                &mut count,
            ),
            0
        );

        assert!(count > 0);

        let context_attrs = [
            0x3098, 3,
            0x3038,
        ];

        let context = eglCreateContext(
            display,
            config,
            ptr::null_mut(),
            context_attrs.as_ptr(),
        );

        assert!(
            !context.is_null(),
            "Context error: {:#x}",
            eglGetError()
        );

        assert_ne!(
            eglMakeCurrent(
                display,
                ptr::null_mut(),
                ptr::null_mut(),
                context,
            ),
            0
        );

        let gl = glow::Context::from_loader_function(
            |name| {
                let name = CString::new(name).unwrap();
                eglGetProcAddress(name.as_ptr())
            }
        );

        println!("==============================");

        println!(
            "Vendor: {}",
            gl.get_parameter_string(glow::VENDOR)
        );

        println!(
            "Renderer: {}",
            gl.get_parameter_string(glow::RENDERER)
        );

        println!(
            "Version: {}",
            gl.get_parameter_string(glow::VERSION)
        );

        println!("==============================");

        let framebuffer = gl.create_framebuffer()?;

        gl.bind_framebuffer(
            glow::FRAMEBUFFER,
            Some(framebuffer),
        );

        let renderbuffer = gl.create_renderbuffer()?;

        gl.bind_renderbuffer(
            glow::RENDERBUFFER,
            Some(renderbuffer),
        );

        gl.renderbuffer_storage(
            glow::RENDERBUFFER,
            glow::RGBA8,
            WIDTH,
            HEIGHT,
        );

        gl.framebuffer_renderbuffer(
            glow::FRAMEBUFFER,
            glow::COLOR_ATTACHMENT0,
            glow::RENDERBUFFER,
            Some(renderbuffer),
        );

        assert_eq!(
            gl.check_framebuffer_status(
                glow::FRAMEBUFFER
            ),
            glow::FRAMEBUFFER_COMPLETE
        );

        let program = create_program(&gl)?;

        gl.use_program(Some(program));

        println!("Vertex Shader: OK");
        println!("Fragment Shader: OK");

        let vao = gl.create_vertex_array()?;

        gl.bind_vertex_array(Some(vao));

        gl.viewport(0, 0, WIDTH, HEIGHT);

        gl.enable(glow::BLEND);

        gl.blend_func_separate(
            glow::SRC_ALPHA,
            glow::ONE_MINUS_SRC_ALPHA,
            glow::ONE,
            glow::ONE_MINUS_SRC_ALPHA,
        );

        gl.clear_color(
            12.0 / 255.0,
            22.0 / 255.0,
            40.0 / 255.0,
            1.0,
        );

        gl.clear(glow::COLOR_BUFFER_BIT);

        let rect_location =
            gl.get_uniform_location(program, "u_rect");

        let color_location =
            gl.get_uniform_location(program, "u_color");

        let radius_location =
            gl.get_uniform_location(program, "u_radius");

        let resolution_location =
            gl.get_uniform_location(
                program,
                "u_resolution",
            );

        gl.uniform_2_f32(
            resolution_location.as_ref(),
            WIDTH as f32,
            HEIGHT as f32,
        );

        let draw = |
            rect: [f32; 4],
            color: [f32; 4],
            radius: f32,
        | {
            gl.uniform_4_f32_slice(
                rect_location.as_ref(),
                &rect,
            );

            gl.uniform_4_f32_slice(
                color_location.as_ref(),
                &color,
            );

            gl.uniform_1_f32(
                radius_location.as_ref(),
                radius,
            );

            gl.draw_arrays(
                glow::TRIANGLES,
                0,
                6,
            );
        };

        // Rounded rectangle
        draw(
            [220.0, 200.0, 570.0, 400.0],
            [
                32.0 / 255.0,
                80.0 / 255.0,
                160.0 / 255.0,
                1.0,
            ],
            42.0,
        );

        // Transparent circle
        draw(
            [610.0, 220.0, 360.0, 360.0],
            [
                240.0 / 255.0,
                120.0 / 255.0,
                40.0 / 255.0,
                0.5,
            ],
            180.0,
        );

        // Decorative capsules
        draw(
            [280.0, 275.0, 220.0, 24.0],
            [0.2, 0.9, 0.8, 1.0],
            12.0,
        );

        draw(
            [280.0, 335.0, 260.0, 14.0],
            [1.0, 1.0, 1.0, 0.5],
            7.0,
        );

        draw(
            [280.0, 370.0, 190.0, 14.0],
            [1.0, 1.0, 1.0, 0.3],
            7.0,
        );

        let mut pixels =
            vec![0u8; (WIDTH * HEIGHT * 4) as usize];

        gl.read_pixels(
            0,
            0,
            WIDTH,
            HEIGHT,
            glow::RGBA,
            glow::UNSIGNED_BYTE,
            glow::PixelPackData::Slice(
                Some(&mut pixels)
            ),
        );

        assert_eq!(
            gl.get_error(),
            glow::NO_ERROR
        );

        let mut output =
            image::RgbaImage::from_raw(
                WIDTH as u32,
                HEIGHT as u32,
                pixels,
            )
            .ok_or("Invalid image buffer")?;

        image::imageops::flip_vertical_in_place(
            &mut output
        );

        let check = |
            x: u32,
            y: u32,
            expected: [u8; 4],
        | {
            let actual = output.get_pixel(x, y).0;

            println!(
                "Pixel ({}, {}): {:?}",
                x, y, actual
            );

            for i in 0..4 {
                assert!(
                    actual[i].abs_diff(expected[i]) <= 2,
                    "Pixel mismatch"
                );
            }
        };

        check(10, 10, [12, 22, 40, 255]);

        check(350, 500, [32, 80, 160, 255]);

        check(730, 400, [136, 100, 100, 255]);

        check(880, 400, [126, 71, 40, 255]);

        output.save("gpu-output.png")?;

        println!("GPU Alpha Blending: PASSED");
        println!("GPU Shapes: PASSED");
        println!("Saved: gpu-output.png");

        gl.delete_vertex_array(vao);
        gl.delete_program(program);
        gl.delete_renderbuffer(renderbuffer);
        gl.delete_framebuffer(framebuffer);

        eglMakeCurrent(
            display,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
        );

        eglDestroyContext(display, context);
        eglTerminate(display);
        gbm_device_destroy(gbm);
    }

    Ok(())
}