
use drm::buffer::Buffer;
use drm::control::{self, Device as ControlDevice};
use crate::renderer::canvas::{Canvas, DirtyRect};
use crate::backend::drm::device::DrmCard;
use crate::models::pipeline::DisplayPipeline;

use super::buffer::create_buffer;
use super::atomic::commit_primary_plane;

use std::num::NonZeroU32;

pub struct Presenter {
    card: DrmCard,

    buffer_a: control::dumbbuffer::DumbBuffer,
    buffer_b: control::dumbbuffer::DumbBuffer,

    framebuffer_a: control::framebuffer::Handle,
    framebuffer_b: control::framebuffer::Handle,

    plane: control::plane::Handle,
    crtc: control::crtc::Handle,

    width: u32,
    height: u32,

    next_buffer: bool,
}

impl Presenter {
    pub fn new(
        card: DrmCard,
        pipeline: &DisplayPipeline,
        width: u32,
        height: u32,
    ) -> Result<Self, Box<dyn std::error::Error>> {

        let buffer_a = create_buffer(&card, width, height)?;
        let buffer_b = create_buffer(&card, width, height)?;

        let framebuffer_a = card.add_framebuffer(&buffer_a, 24, 32)?;
        let framebuffer_b = card.add_framebuffer(&buffer_b, 24, 32)?;

        let plane = control::plane::Handle::from(
            NonZeroU32::new(pipeline.primary_plane_id)
                .ok_or("Invalid plane ID")?
        );

        let crtc = control::crtc::Handle::from(
            NonZeroU32::new(pipeline.crtc_id)
                .ok_or("Invalid CRTC ID")?
        );

        Ok(Self {
            card,

            buffer_a,
            buffer_b,

            framebuffer_a,
            framebuffer_b,

            plane,
            crtc,

            width,
            height,

            next_buffer: false,
        })
    }

    fn upload_regions(
    card: &DrmCard,
    width: u32,
    height: u32,
    buffer: &mut control::dumbbuffer::DumbBuffer,
    canvas: &Canvas,
    regions: &[DirtyRect],
) -> Result<(), Box<dyn std::error::Error>> {

    if canvas.width() != width || canvas.height() != height {
        return Err("Canvas dimensions do not match Presenter".into());
    }

    let pitch = buffer.pitch() as usize;

    let mut mapping = card.map_dumb_buffer(buffer)?;
    let pixels = mapping.as_mut();

    for rect in regions {
        let end_x = rect.x.checked_add(rect.width)
            .ok_or("Invalid dirty rectangle")?;

        let end_y = rect.y.checked_add(rect.height)
            .ok_or("Invalid dirty rectangle")?;

        if rect.width == 0 || rect.height == 0 ||
            end_x > width || end_y > height {
            return Err("Dirty rectangle is outside Canvas".into());
        }

        for y in rect.y..end_y {
            for x in rect.x..end_x {

                let color = canvas.pixels()[
                    y as usize * width as usize + x as usize
                ];

                let offset = y as usize * pitch + x as usize * 4;

                pixels[offset] = color.b;
                pixels[offset + 1] = color.g;
                pixels[offset + 2] = color.r;
                pixels[offset + 3] = 0;
            }
        }
    }

    Ok(())
}

fn upload(
    card: &DrmCard,
    width: u32,
    height: u32,
    buffer: &mut control::dumbbuffer::DumbBuffer,
    canvas: &Canvas,
) -> Result<(), Box<dyn std::error::Error>> {

        if canvas.width() != width || canvas.height() != height {
            return Err("Canvas dimensions do not match Presenter".into());
        }

        let pitch = buffer.pitch() as usize;

        let mut mapping = card.map_dumb_buffer(buffer)?;
        let pixels = mapping.as_mut();

        for y in 0..height as usize {
            for x in 0..width as usize {

                let color = canvas.pixels()[y * width as usize + x];

                let offset = y * pitch + x * 4;

                // XRGB8888 - Little Endian: B, G, R, X
                pixels[offset] = color.b;
                pixels[offset + 1] = color.g;
                pixels[offset + 2] = color.r;
                pixels[offset + 3] = 0;
            }
        }

        Ok(())
    }

    pub fn present(
    &mut self,
    canvas: &Canvas,
    regions: &[DirtyRect],
) -> Result<(), Box<dyn std::error::Error>> {

    if regions.is_empty() {
        return Ok(());
    }

    if !self.next_buffer {

        // Update inactive buffer A
        Self::upload_regions(
            &self.card,
            self.width,
            self.height,
            &mut self.buffer_a,
            canvas,
            regions,
        )?;

        // Display A
        commit_primary_plane(
            &self.card,
            self.plane,
            self.crtc,
            self.framebuffer_a,
            self.width,
            self.height,
        )?;

        // Synchronize B
        Self::upload_regions(
            &self.card,
            self.width,
            self.height,
            &mut self.buffer_b,
            canvas,
            regions,
        )?;

    } else {

        // Update inactive buffer B
        Self::upload_regions(
            &self.card,
            self.width,
            self.height,
            &mut self.buffer_b,
            canvas,
            regions,
        )?;

        // Display B
        commit_primary_plane(
            &self.card,
            self.plane,
            self.crtc,
            self.framebuffer_b,
            self.width,
            self.height,
        )?;

        // Synchronize A
        Self::upload_regions(
            &self.card,
            self.width,
            self.height,
            &mut self.buffer_a,
            canvas,
            regions,
        )?;
    }

    self.next_buffer = !self.next_buffer;

    Ok(())
}
}
