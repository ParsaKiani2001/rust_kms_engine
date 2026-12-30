
use drm::buffer::Buffer;
use drm::control::{self, Device as ControlDevice};
use crate::renderer::canvas::{Canvas, DirtyRect};
use crate::backend::drm::device::DrmCard;
use crate::models::pipeline::DisplayPipeline;
use ouroboros::self_referencing;

use drm::control::dumbbuffer::{
    DumbBuffer,
    DumbMapping,
};
use super::buffer::create_buffer;
use super::atomic::{
    commit_primary_plane,
    PlaneProperties,
};

use std::num::NonZeroU32;
#[self_referencing]
struct MappedBuffer {
    pitch: usize,

    buffer: DumbBuffer,

    #[borrows(mut buffer)]
    #[not_covariant]
    mapping: DumbMapping<'this>,
}
pub struct Presenter {
    card: DrmCard,
    plane_properties: PlaneProperties,
    initialized: bool,
    buffers_synced: bool,
    buffer_a: MappedBuffer,
    buffer_b: MappedBuffer,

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
let buffer_a = MappedBuffer::try_new(
    buffer_a.pitch() as usize,
    buffer_a,
    |buffer| card.map_dumb_buffer(buffer),
)?;

let buffer_b = MappedBuffer::try_new(
    buffer_b.pitch() as usize,
    buffer_b,
    |buffer| card.map_dumb_buffer(buffer),
)?;
        let plane = control::plane::Handle::from(
            NonZeroU32::new(pipeline.primary_plane_id)
                .ok_or("Invalid plane ID")?
        );

        let crtc = control::crtc::Handle::from(
            NonZeroU32::new(pipeline.crtc_id)
                .ok_or("Invalid CRTC ID")?
        );
        let plane_properties = PlaneProperties::new(
    &card,
    plane,
)?;

        Ok(Self {
             card,
    plane_properties,
    initialized: false,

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
    _card: &DrmCard,
    width: u32,
    height: u32,
    buffer: &mut MappedBuffer,
    canvas: &Canvas,
    regions: &[DirtyRect],
) -> Result<(), Box<dyn std::error::Error>> {

    if canvas.width() != width
        || canvas.height() != height
    {
        return Err(
            "Canvas dimensions do not match Presenter".into()
        );
    }

    let pitch = *buffer.borrow_pitch();
    let stride = width as usize * 4;

    let source: &[u8] =
        bytemuck::cast_slice(canvas.pixels());

    buffer.with_mapping_mut(
        |mapping| -> Result<(), Box<dyn std::error::Error>> {

            let pixels: &mut [u8] = mapping.as_mut();

            if pitch < stride
                || pixels.len() < pitch * height as usize
            {
                return Err(
                    "Invalid DRM buffer size".into()
                );
            }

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
                        "Invalid dirty rectangle".into()
                    );
                }

                // Full-frame fast path
                if rect.x == 0
                    && rect.y == 0
                    && rect.width == width
                    && rect.height == height
                    && pitch == stride
                {
                    pixels[..source.len()]
                        .copy_from_slice(source);

                    continue;
                }

                // Dirty rectangles and padded buffers
                let x = rect.x as usize * 4;
                let row_bytes = rect.width as usize * 4;

                for y in rect.y as usize..end_y as usize {

                    let src = y * stride + x;
                    let dst = y * pitch + x;

                    pixels[dst..dst + row_bytes]
                        .copy_from_slice(
                            &source[src..src + row_bytes]
                        );
                }
            }

            Ok(())
        },
    )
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
    &self.plane_properties,
    self.initialized,
)?;

self.initialized = true;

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
