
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
    buffers_synced: bool,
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
            buffers_synced: false,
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
        return Err(
            "Canvas dimensions do not match Presenter".into()
        );
    }

    let pitch: usize = buffer.pitch() as usize;
    let stride: usize = width as usize;

    let mut mapping = card.map_dumb_buffer(buffer)?;
    let pixels = mapping.as_mut();

    let source = canvas.pixels();

    for rect in regions {

        let end_x = rect.x
            .checked_add(rect.width)
            .ok_or("Invalid dirty rectangle")?;

        let end_y = rect.y
            .checked_add(rect.height)
            .ok_or("Invalid dirty rectangle")?;

        if rect.width == 0
            || rect.height == 0
            || end_x > width
            || end_y > height
        {
            return Err(
                "Dirty rectangle is outside Canvas".into()
            );
        }

        // Convert once before entering the loop
        let x: usize = rect.x as usize;
        let y_start: usize = rect.y as usize;
        let y_end: usize = end_y as usize;
        let rect_width: usize = rect.width as usize;
        let row_bytes: usize = rect_width * 4;

        for y in y_start..y_end {

            let src_start = y * stride + x;
            let src_end = src_start + rect_width;

            let dst_start = y * pitch + x * 4;
            let dst_end = dst_start + row_bytes;

            let src_row = &source[src_start..src_end];

            let dst_row = &mut pixels[dst_start..dst_end];

            for (color, pixel) in src_row
                .iter()
                .zip(dst_row.chunks_exact_mut(4))
            {
                pixel.copy_from_slice(&[
                    color.b,
                    color.g,
                    color.r,
                    0,
                ]);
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

    let full_frame = regions.iter().any(|r| {
        r.x == 0
            && r.y == 0
            && r.width == self.width
            && r.height == self.height
    });

    let was_synced = self.buffers_synced;

    let full_region = [DirtyRect {
        x: 0,
        y: 0,
        width: self.width,
        height: self.height,
    }];

    let upload_regions = if full_frame || !was_synced {
        &full_region[..]
    } else {
        regions
    };

    let (back_buffer, framebuffer, old_buffer) =
        if !self.next_buffer {
            (
                &mut self.buffer_a,
                self.framebuffer_a,
                &mut self.buffer_b,
            )
        } else {
            (
                &mut self.buffer_b,
                self.framebuffer_b,
                &mut self.buffer_a,
            )
        };

    self.buffers_synced = false;

    Self::upload_regions(
        &self.card,
        self.width,
        self.height,
        back_buffer,
        canvas,
        upload_regions,
    )?;

    commit_primary_plane(
        &self.card,
        self.plane,
        self.crtc,
        framebuffer,
        self.width,
        self.height,
    )?;

    self.next_buffer = !self.next_buffer;

    // Full-frame rendering:
    // No need to synchronize the old buffer.
    if full_frame {
        return Ok(());
    }

    // Partial rendering:
    // Keep both buffers synchronized.
    Self::upload_regions(
        &self.card,
        self.width,
        self.height,
        old_buffer,
        canvas,
        upload_regions,
    )?;

    self.buffers_synced = true;

    Ok(())
}
}
