use drm::buffer::{Buffer, DrmFourcc};
use drm::control::{Device as ControlDevice,dumbbuffer::DumbBuffer,};
use crate::renderer::Canvas;
use crate::backend::drm::device::DrmCard;

pub fn create_buffer(card: &DrmCard,width: u32,height: u32,) -> Result<DumbBuffer, Box<dyn std::error::Error>> {
    let buffer = card.create_dumb_buffer((width, height),DrmFourcc::Xrgb8888,32,)?;
    Ok(buffer)
}

pub fn clear(card: &DrmCard,buffer: &mut DumbBuffer,color: [u8; 4],) -> Result<(), Box<dyn std::error::Error>> {
    let pitch = buffer.pitch() as usize;
    let (width, height) = buffer.size();
    let mut mapping = card.map_dumb_buffer(buffer)?;
    let pixels = mapping.as_mut();
    for y in 0..height as usize {
        for x in 0..width as usize {
            let offset = y * pitch + x * 4;

            pixels[offset..offset + 4].copy_from_slice(&color);
        }
    }
    Ok(())
}

pub fn draw_rect(card: &DrmCard,buffer: &mut DumbBuffer,x: u32,y: u32,width: u32,height: u32,color: [u8; 4],) -> Result<(), Box<dyn std::error::Error>> {
    let (buffer_width, buffer_height) = buffer.size();
    let right = x.saturating_add(width).min(buffer_width);
    let bottom = y.saturating_add(height).min(buffer_height);
    if x >= right || y >= bottom {return Ok(());}
    let pitch = buffer.pitch() as usize;
    let mut mapping = card.map_dumb_buffer(buffer)?;
    let pixels = mapping.as_mut();
    for py in y..bottom {
        for px in x..right {
            let offset = py as usize * pitch + px as usize * 4;
            pixels[offset..offset + 4].copy_from_slice(&color);
        }
    }
    Ok(())
}


pub fn upload_canvas(
    card: &DrmCard,
    buffer: &mut DumbBuffer,
    canvas: &Canvas,
) -> Result<(), Box<dyn std::error::Error>> {

    let (buffer_width, buffer_height) = buffer.size();

    if canvas.width() != buffer_width || canvas.height() != buffer_height {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Canvas dimensions do not match DRM buffer",
        ).into());
    }

    let pitch = buffer.pitch() as usize;

    let mut mapping = card.map_dumb_buffer(buffer)?;
    let pixels = mapping.as_mut();

    for y in 0..canvas.height() as usize {
        for x in 0..canvas.width() as usize {

            let color = canvas.pixels()[y * canvas.width() as usize + x];

            let offset = y * pitch + x * 4;

            pixels[offset] = color.b;
            pixels[offset + 1] = color.g;
            pixels[offset + 2] = color.r;
            pixels[offset + 3] = 0;
        }
    }

    // بررسی پیکسل مرکز تصویر
    let x = canvas.width() as usize / 2;
    let y = canvas.height() as usize / 2;

    let offset = y * pitch + x * 4;

    println!(
        "Center pixel: B={} G={} R={}",
        pixels[offset],
        pixels[offset + 1],
        pixels[offset + 2],
    );

    Ok(())
}
