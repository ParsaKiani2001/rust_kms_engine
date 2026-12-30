use std::ffi::{CStr, c_char, c_void};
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

    fn eglDestroyContext(
        display: Handle,
        context: Handle,
    ) -> u32;

    fn eglTerminate(display: Handle) -> u32;

    fn eglGetError() -> u32;
}

#[link(name = "GLESv2")]
unsafe extern "C" {
    fn glGetString(name: u32) -> *const c_char;

    fn glGenFramebuffers(
        count: i32,
        ids: *mut u32,
    );

    fn glBindFramebuffer(
        target: u32,
        id: u32,
    );

    fn glGenRenderbuffers(
        count: i32,
        ids: *mut u32,
    );

    fn glBindRenderbuffer(
        target: u32,
        id: u32,
    );

    fn glRenderbufferStorage(
        target: u32,
        format: u32,
        width: i32,
        height: i32,
    );

    fn glFramebufferRenderbuffer(
        target: u32,
        attachment: u32,
        renderbuffer_target: u32,
        renderbuffer: u32,
    );

    fn glCheckFramebufferStatus(
        target: u32,
    ) -> u32;

    fn glClearColor(
        r: f32,
        g: f32,
        b: f32,
        a: f32,
    );

    fn glClear(mask: u32);

    fn glReadPixels(
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        format: u32,
        kind: u32,
        data: *mut c_void,
    );

    fn glGetError() -> u32;

    fn glDeleteFramebuffers(
        count: i32,
        ids: *const u32,
    );

    fn glDeleteRenderbuffers(
        count: i32,
        ids: *const u32,
    );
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

        assert!(!gbm.is_null(), "GBM initialization failed");

        let display = eglGetPlatformDisplay(
            0x31D7, // EGL_PLATFORM_GBM_KHR
            gbm,
            ptr::null(),
        );

        assert!(
            !display.is_null(),
            "EGL display failed: {:#x}",
            eglGetError()
        );

        let mut major = 0;
        let mut minor = 0;

        assert_ne!(
            eglInitialize(
                display,
                &mut major,
                &mut minor
            ),
            0,
            "EGL init failed: {:#x}",
            eglGetError()
        );

        println!("EGL Version: {}.{}", major, minor);

        assert_ne!(
            eglBindAPI(0x30A0),
            0,
            "OpenGL ES binding failed"
        );

        let attrs = [
            0x3033, 0,      // EGL_SURFACE_TYPE
            0x3040, 0x0040, // EGL_OPENGL_ES3_BIT
            0x3024, 8,      // RED
            0x3023, 8,      // GREEN
            0x3022, 8,      // BLUE
            0x3038,         // EGL_NONE
        ];

        let mut config = ptr::null_mut();
        let mut count = 0;

        assert_ne!(
            eglChooseConfig(
                display,
                attrs.as_ptr(),
                &mut config,
                1,
                &mut count
            ),
            0,
            "EGL config failed"
        );

        assert!(count > 0, "No EGL config");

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
            "Context failed: {:#x}",
            eglGetError()
        );

        assert_ne!(
            eglMakeCurrent(
                display,
                ptr::null_mut(),
                ptr::null_mut(),
                context
            ),
            0,
            "MakeCurrent failed: {:#x}",
            eglGetError()
        );

        for (label, id) in [
            ("Vendor", 0x1F00),
            ("Renderer", 0x1F01),
            ("Version", 0x1F02),
            ("GLSL", 0x8B8C),
        ] {
            let value = glGetString(id);

            if !value.is_null() {
                println!(
                    "{}: {}",
                    label,
                    CStr::from_ptr(value)
                        .to_string_lossy()
                );
            }
        }

        let mut fbo = 0;
        let mut rbo = 0;

        glGenFramebuffers(1, &mut fbo);
        glBindFramebuffer(0x8D40, fbo);

        glGenRenderbuffers(1, &mut rbo);
        glBindRenderbuffer(0x8D41, rbo);

        glRenderbufferStorage(
            0x8D41,
            0x8058, // GL_RGBA8
            1280,
            800,
        );

        glFramebufferRenderbuffer(
            0x8D40,
            0x8CE0,
            0x8D41,
            rbo,
        );

        assert_eq!(
            glCheckFramebufferStatus(0x8D40),
            0x8CD5,
            "Framebuffer incomplete"
        );

        println!("Framebuffer: 1280x800 RGBA8");

        glClearColor(1.0, 0.0, 0.0, 1.0);
        glClear(0x4000);

        let mut pixel = [0u8; 4];

        glReadPixels(
            640,
            400,
            1,
            1,
            0x1908, // GL_RGBA
            0x1401, // GL_UNSIGNED_BYTE
            pixel.as_mut_ptr().cast(),
        );

        assert_eq!(glGetError(), 0);

        println!("Pixel: {:?}", pixel);

        assert_eq!(pixel, [255, 0, 0, 255]);

        println!("GPU framebuffer test: PASSED");

        glDeleteFramebuffers(1, &fbo);
        glDeleteRenderbuffers(1, &rbo);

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