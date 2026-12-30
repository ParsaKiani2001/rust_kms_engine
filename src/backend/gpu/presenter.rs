use std::num::NonZeroU32;
use std::os::fd::{AsFd, AsRawFd};

use drm::control::{
    self,
    Device as ControlDevice,
};

use crate::backend::drm::{
    atomic::{
        commit_primary_plane,
        PlaneProperties,
    },
    device::DrmCard,
    modeset::{
        save_state,
        restore_state,
        CrtcState,
    },
};

use crate::models::pipeline::DisplayPipeline;

use super::device::GpuDevice;
use super::ffi::*;

struct FrontBuffer {
    bo: Handle,
    framebuffer: u32,
}

pub struct GpuPresenter<'a> {
    card: &'a DrmCard,
    gpu: &'a GpuDevice,

    saved: CrtcState,

    plane: control::plane::Handle,
    crtc: control::crtc::Handle,

    properties: PlaneProperties,

    current: Option<FrontBuffer>,

    initialized: bool,
    mode: control::Mode,
}

impl<'a> GpuPresenter<'a> {
    pub fn new(
        card: &'a DrmCard,
        gpu: &'a GpuDevice,
        pipeline: &DisplayPipeline,
    ) -> Result<Self, Box<dyn std::error::Error>> {

        let saved = save_state(card, pipeline)?;

        let plane = control::plane::Handle::from(
            NonZeroU32::new(pipeline.primary_plane_id)
                .ok_or("Invalid plane")?
        );

        let crtc = control::crtc::Handle::from(
            NonZeroU32::new(pipeline.crtc_id)
                .ok_or("Invalid CRTC")?
        );

        let properties =
            PlaneProperties::new(card, plane)?;

        let connector =
            card.get_connector(saved.connector, false)?;

        let mode = connector
            .modes()
            .iter()
            .find(|mode| {
                let (w, h) = mode.size();

                w as u32 == gpu.width
                    && h as u32 == gpu.height
            })
            .cloned()
            .ok_or("Requested display mode unavailable")?;

        Ok(Self {
            card,
            gpu,
            saved,
            plane,
            crtc,
            properties,
            current: None,
            initialized: false,
            mode,
        })
    }

    fn register(
        &self,
        bo: Handle,
    ) -> Result<u32, Box<dyn std::error::Error>> {
        unsafe {
            let fd =
                self.card.as_fd().as_raw_fd();

            let width = gbm_bo_get_width(bo);
            let height = gbm_bo_get_height(bo);
            let format = gbm_bo_get_format(bo);
            let stride = gbm_bo_get_stride(bo);
            let handle = gbm_bo_get_handle(bo).u32;
            let modifier = gbm_bo_get_modifier(bo);

            if format != XRGB8888 {
                return Err(
                    "Unsupported GBM format".into()
                );
            }

            let handles = [handle, 0, 0, 0];
            let pitches = [stride, 0, 0, 0];
            let offsets = [0u32; 4];

            let mut framebuffer = 0u32;

            const INVALID_MODIFIER: u64 =
                0x00ff_ffff_ffff_ffff;

            let result = if modifier != 0
                && modifier != INVALID_MODIFIER
            {
                let modifiers = [modifier, 0, 0, 0];

                drmModeAddFB2WithModifiers(
                    fd,
                    width,
                    height,
                    format,
                    handles.as_ptr(),
                    pitches.as_ptr(),
                    offsets.as_ptr(),
                    modifiers.as_ptr(),
                    &mut framebuffer,
                    2,
                )
            } else {
                drmModeAddFB2(
                    fd,
                    width,
                    height,
                    format,
                    handles.as_ptr(),
                    pitches.as_ptr(),
                    offsets.as_ptr(),
                    &mut framebuffer,
                    0,
                )
            };

            if result != 0 {
                return Err(format!(
                    "DRM framebuffer registration failed: {}",
                    std::io::Error::last_os_error()
                ).into());
            }

            Ok(framebuffer)
        }
    }

    fn release(&self, buffer: FrontBuffer) {
        unsafe {
            let fd =
                self.card.as_fd().as_raw_fd();

            if drmModeRmFB(
                fd,
                buffer.framebuffer,
            ) != 0 {
                eprintln!(
                    "DRM framebuffer release: {}",
                    std::io::Error::last_os_error()
                );
            }

            gbm_surface_release_buffer(
                self.gpu.surface,
                buffer.bo,
            );
        }
    }

    pub fn present(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {

        self.gpu.swap()?;

        let bo = unsafe {
            gbm_surface_lock_front_buffer(
                self.gpu.surface
            )
        };

        if bo.is_null() {
            return Err(
                "GBM front buffer lock failed".into()
            );
        }

        let id = match self.register(bo) {
            Ok(id) => id,

            Err(error) => {
                unsafe {
                    gbm_surface_release_buffer(
                        self.gpu.surface,
                        bo,
                    );
                }

                return Err(error);
            }
        };

        let next = FrontBuffer {
            bo,
            framebuffer: id,
        };

        let framebuffer =
            control::framebuffer::Handle::from(
                NonZeroU32::new(id)
                    .ok_or("Invalid framebuffer ID")?
            );

        let result:
            Result<(), Box<dyn std::error::Error>> =
            if !self.initialized {
                self.card.set_crtc(
                    self.crtc,
                    Some(framebuffer),
                    (0, 0),
                    &[self.saved.connector],
                    Some(self.mode.clone()),
                ).map_err(Into::into)
            } else {
                commit_primary_plane(
                    self.card,
                    self.plane,
                    self.crtc,
                    framebuffer,
                    self.gpu.width,
                    self.gpu.height,
                    &self.properties,
                    true,
                )
            };

        if let Err(error) = result {
            self.release(next);
            return Err(error);
        }

        self.initialized = true;

        if let Some(previous) =
            self.current.replace(next)
        {
            self.release(previous);
        }

        Ok(())
    }
}

impl Drop for GpuPresenter<'_> {
    fn drop(&mut self) {
        if self.initialized {
            if let Err(error) =
                restore_state(
                    self.card,
                    &self.saved,
                )
            {
                eprintln!(
                    "CRTC restore failed: {}",
                    error
                );
            }
        }

        if let Some(current) = self.current.take() {
            self.release(current);
        }
    }
}