use std::ffi::CString;
use std::os::fd::{AsFd, AsRawFd};
use std::ptr;

use glow::HasContext;

use crate::backend::drm::device::DrmCard;

use super::ffi::*;

pub struct GpuDevice {
    pub gl: glow::Context,
    pub gbm: Handle,
    pub surface: Handle,
    pub display: Handle,
    pub egl_surface: Handle,
    pub context: Handle,

    pub width: u32,
    pub height: u32,
}

impl GpuDevice {
    pub fn new(
        card: &DrmCard,
        width: u32,
        height: u32,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        unsafe {
            let fd = card.as_fd().as_raw_fd();

            let gbm = gbm_create_device(fd);

            if gbm.is_null() {
                return Err("GBM device failed".into());
            }

            let display = eglGetPlatformDisplay(
                EGL_PLATFORM_GBM,
                gbm,
                ptr::null(),
            );

            if display.is_null() {
                gbm_device_destroy(gbm);
                return Err("EGL display failed".into());
            }

            let mut major = 0;
            let mut minor = 0;

            if eglInitialize(
                display,
                &mut major,
                &mut minor,
            ) == 0 {
                gbm_device_destroy(gbm);
                return Err("EGL initialization failed".into());
            }

            let mut context = ptr::null_mut();
            let mut surface = ptr::null_mut();
            let mut egl_surface = ptr::null_mut();

            let result = (|| -> Result<(), String> {
                if eglBindAPI(EGL_OPENGL_ES_API) == 0 {
                    return Err("EGL bind API failed".into());
                }

                let attrs = [
                    EGL_SURFACE_TYPE,
                    EGL_WINDOW_BIT,

                    EGL_RENDERABLE_TYPE,
                    EGL_OPENGL_ES3_BIT,

                    EGL_RED_SIZE, 8,
                    EGL_GREEN_SIZE, 8,
                    EGL_BLUE_SIZE, 8,

                    EGL_NONE,
                ];

                let mut count = 0;

                if eglChooseConfig(
                    display,
                    attrs.as_ptr(),
                    ptr::null_mut(),
                    0,
                    &mut count,
                ) == 0 || count == 0 {
                    return Err("No EGL configurations".into());
                }

                let mut configs =
                    vec![ptr::null_mut(); count as usize];

                if eglChooseConfig(
                    display,
                    attrs.as_ptr(),
                    configs.as_mut_ptr(),
                    count,
                    &mut count,
                ) == 0 {
                    return Err("EGL config query failed".into());
                }

                let mut selected = ptr::null_mut();

                for config in configs
                    .into_iter()
                    .take(count as usize)
                {
                    let mut visual = 0;

                    if eglGetConfigAttrib(
                        display,
                        config,
                        EGL_NATIVE_VISUAL_ID,
                        &mut visual,
                    ) != 0 && visual as u32 == XRGB8888 {
                        selected = config;
                        break;
                    }
                }

                if selected.is_null() {
                    return Err(
                        "No XRGB8888 EGL configuration".into()
                    );
                }

                let context_attrs = [
                    EGL_CONTEXT_CLIENT_VERSION,
                    3,
                    EGL_NONE,
                ];

                context = eglCreateContext(
                    display,
                    selected,
                    ptr::null_mut(),
                    context_attrs.as_ptr(),
                );

                if context.is_null() {
                    return Err(format!(
                        "EGL context failed: {:#x}",
                        eglGetError()
                    ));
                }

                surface = gbm_surface_create(
                    gbm,
                    width,
                    height,
                    XRGB8888,
                    GBM_BO_USE_RENDERING
                        | GBM_BO_USE_SCANOUT,
                );

                if surface.is_null() {
                    return Err(
                        "GBM scanout surface failed".into()
                    );
                }

                egl_surface = eglCreateWindowSurface(
                    display,
                    selected,
                    surface,
                    ptr::null(),
                );

                if egl_surface.is_null() {
                    return Err(format!(
                        "EGL window surface failed: {:#x}",
                        eglGetError()
                    ));
                }

                if eglMakeCurrent(
                    display,
                    egl_surface,
                    egl_surface,
                    context,
                ) == 0 {
                    return Err(format!(
                        "EGL MakeCurrent failed: {:#x}",
                        eglGetError()
                    ));
                }

                Ok(())
            })();

            if let Err(error) = result {
                if !egl_surface.is_null() {
                    eglDestroySurface(display, egl_surface);
                }

                if !context.is_null() {
                    eglDestroyContext(display, context);
                }

                if !surface.is_null() {
                    gbm_surface_destroy(surface);
                }

                eglTerminate(display);
                gbm_device_destroy(gbm);

                return Err(error.into());
            }

            let gl = glow::Context::from_loader_function(
                |name| {
                    let name = CString::new(name).unwrap();
                    eglGetProcAddress(name.as_ptr())
                }
            );

            println!("==============================");
            println!("GPU Backend enabled");
            println!("EGL: {}.{}", major, minor);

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

            println!("Resolution: {}x{}", width, height);
            println!("==============================");

            if eglSwapInterval(display, 0) == 0 {
                eprintln!("EGL swap interval 0 unavailable");
            }

            gl.viewport(
                0,
                0,
                width as i32,
                height as i32,
            );

            gl.enable(glow::BLEND);

            gl.blend_func_separate(
                glow::SRC_ALPHA,
                glow::ONE_MINUS_SRC_ALPHA,
                glow::ONE,
                glow::ONE_MINUS_SRC_ALPHA,
            );

            Ok(Self {
                gl,
                gbm,
                surface,
                display,
                egl_surface,
                context,
                width,
                height,
            })
        }
    }

    pub fn swap(&self) -> Result<(), String> {
        unsafe {
            if eglSwapBuffers(
                self.display,
                self.egl_surface,
            ) == 0 {
                return Err(format!(
                    "EGL swap failed: {:#x}",
                    eglGetError()
                ));
            }
        }

        Ok(())
    }
}

impl Drop for GpuDevice {
    fn drop(&mut self) {
        unsafe {
            eglMakeCurrent(
                self.display,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );

            eglDestroySurface(
                self.display,
                self.egl_surface,
            );

            eglDestroyContext(
                self.display,
                self.context,
            );

            gbm_surface_destroy(self.surface);

            eglTerminate(self.display);

            gbm_device_destroy(self.gbm);
        }
    }
}