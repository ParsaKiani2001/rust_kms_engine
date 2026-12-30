use std::ffi::{c_char, c_void};

pub type Handle = *mut c_void;

pub const EGL_PLATFORM_GBM: u32 = 0x31D7;
pub const EGL_OPENGL_ES_API: u32 = 0x30A0;

pub const EGL_NONE: i32 = 0x3038;
pub const EGL_SURFACE_TYPE: i32 = 0x3033;
pub const EGL_WINDOW_BIT: i32 = 0x0004;
pub const EGL_RENDERABLE_TYPE: i32 = 0x3040;
pub const EGL_OPENGL_ES3_BIT: i32 = 0x0040;

pub const EGL_RED_SIZE: i32 = 0x3024;
pub const EGL_GREEN_SIZE: i32 = 0x3023;
pub const EGL_BLUE_SIZE: i32 = 0x3022;

pub const EGL_NATIVE_VISUAL_ID: i32 = 0x302E;
pub const EGL_CONTEXT_CLIENT_VERSION: i32 = 0x3098;

pub const XRGB8888: u32 = 0x34325258;

pub const GBM_BO_USE_SCANOUT: u32 = 1;
pub const GBM_BO_USE_RENDERING: u32 = 4;

#[repr(C)]
pub union GbmHandle {
    pub ptr: *mut c_void,
    pub s32: i32,
    pub u32: u32,
    pub u64: u64,
}

#[link(name = "gbm")]
unsafe extern "C" {
    pub fn gbm_create_device(fd: i32) -> Handle;

    pub fn gbm_device_destroy(device: Handle);

    pub fn gbm_surface_create(
        device: Handle,
        width: u32,
        height: u32,
        format: u32,
        flags: u32,
    ) -> Handle;

    pub fn gbm_surface_destroy(surface: Handle);

    pub fn gbm_surface_lock_front_buffer(
        surface: Handle,
    ) -> Handle;

    pub fn gbm_surface_release_buffer(
        surface: Handle,
        bo: Handle,
    );

    pub fn gbm_bo_get_width(bo: Handle) -> u32;
    pub fn gbm_bo_get_height(bo: Handle) -> u32;
    pub fn gbm_bo_get_stride(bo: Handle) -> u32;
    pub fn gbm_bo_get_format(bo: Handle) -> u32;
    pub fn gbm_bo_get_handle(bo: Handle) -> GbmHandle;
    pub fn gbm_bo_get_modifier(bo: Handle) -> u64;
}

#[link(name = "EGL")]
unsafe extern "C" {
    pub fn eglGetPlatformDisplay(
        platform: u32,
        native: Handle,
        attrs: *const isize,
    ) -> Handle;

    pub fn eglInitialize(
        display: Handle,
        major: *mut i32,
        minor: *mut i32,
    ) -> u32;

    pub fn eglBindAPI(api: u32) -> u32;

    pub fn eglChooseConfig(
        display: Handle,
        attrs: *const i32,
        configs: *mut Handle,
        count: i32,
        found: *mut i32,
    ) -> u32;

    pub fn eglGetConfigAttrib(
        display: Handle,
        config: Handle,
        attribute: i32,
        value: *mut i32,
    ) -> u32;

    pub fn eglCreateContext(
        display: Handle,
        config: Handle,
        share: Handle,
        attrs: *const i32,
    ) -> Handle;

    pub fn eglCreateWindowSurface(
        display: Handle,
        config: Handle,
        native: Handle,
        attrs: *const i32,
    ) -> Handle;

    pub fn eglMakeCurrent(
        display: Handle,
        draw: Handle,
        read: Handle,
        context: Handle,
    ) -> u32;

    pub fn eglGetProcAddress(
        name: *const c_char,
    ) -> *const c_void;

    pub fn eglSwapBuffers(
        display: Handle,
        surface: Handle,
    ) -> u32;

    pub fn eglSwapInterval(
        display: Handle,
        interval: i32,
    ) -> u32;

    pub fn eglDestroyContext(
        display: Handle,
        context: Handle,
    ) -> u32;

    pub fn eglDestroySurface(
        display: Handle,
        surface: Handle,
    ) -> u32;

    pub fn eglTerminate(display: Handle) -> u32;

    pub fn eglGetError() -> u32;
}

#[link(name = "drm")]
unsafe extern "C" {
    pub fn drmModeAddFB2(
        fd: i32,
        width: u32,
        height: u32,
        format: u32,
        handles: *const u32,
        pitches: *const u32,
        offsets: *const u32,
        framebuffer: *mut u32,
        flags: u32,
    ) -> i32;

    pub fn drmModeAddFB2WithModifiers(
        fd: i32,
        width: u32,
        height: u32,
        format: u32,
        handles: *const u32,
        pitches: *const u32,
        offsets: *const u32,
        modifiers: *const u64,
        framebuffer: *mut u32,
        flags: u32,
    ) -> i32;

    pub fn drmModeRmFB(
        fd: i32,
        framebuffer: u32,
    ) -> i32;
}