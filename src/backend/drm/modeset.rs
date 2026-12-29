use drm::control::{
    self,
    Device as ControlDevice,
};

use drm::control::dumbbuffer::DumbBuffer;
use std::num::NonZeroU32;
use crate::backend::drm::device::DrmCard;
use crate::models::pipeline::DisplayPipeline;
use drm::control::{
    connector,
    crtc,
    framebuffer,
};

pub struct CrtcState {
    pub crtc: crtc::Handle,
    pub connector: connector::Handle,
    pub framebuffer: Option<framebuffer::Handle>,
    pub mode: Option<control::Mode>,
    pub position: (u32, u32),
}
pub fn save_state(
    card: &DrmCard,
    pipeline: &DisplayPipeline,
) -> Result<CrtcState, Box<dyn std::error::Error>> {

    let crtc = crtc::Handle::from(
        NonZeroU32::new(pipeline.crtc_id)
            .ok_or("Invalid CRTC ID")?
    );

    let connector = connector::Handle::from(
        NonZeroU32::new(pipeline.connector_id)
            .ok_or("Invalid Connector ID")?
    );

    let info = card.get_crtc(crtc)?;

    Ok(CrtcState {
        crtc,
        connector,
        framebuffer: info.framebuffer(),
        mode: info.mode(),
        position: info.position(),
    })
}


pub fn restore_state(
    card: &DrmCard,
    state: &CrtcState,
) -> Result<(), Box<dyn std::error::Error>> {

    card.set_crtc(
        state.crtc,
        state.framebuffer,
        state.position,
        &[state.connector],
        state.mode,
    )?;

    println!("Previous CRTC state restored.");

    Ok(())
}
pub fn present(
    card: &DrmCard,
    pipeline: &DisplayPipeline,
    buffer: &DumbBuffer,
) -> Result<control::framebuffer::Handle, Box<dyn std::error::Error>> {

    // 1. Convert buffer to framebuffer
    let framebuffer = card.add_framebuffer(
        buffer,
        24,
        32,
    )?;

    // 2. Get connector information
    let connector_handle =
        control::connector::Handle::from(NonZeroU32::new(pipeline.connector_id).ok_or("Invalid connector ID")?);

    let connector_info = card.get_connector(connector_handle, false)?;

    // 3. Get display mode
    let mode = connector_info
        .modes()
        .first()
        .cloned()
        .ok_or("No display mode available")?;

    // 4. Validate buffer dimensions
    let (buffer_width, buffer_height) = drm::buffer::Buffer::size(buffer);
    let (mode_width, mode_height) = mode.size();

    if buffer_width != u32::from(mode_width)
        || buffer_height != u32::from(mode_height)
    {
        card.destroy_framebuffer(framebuffer)?;
        return Err("Buffer size does not match display mode".into());
    }

    // 5. Convert CRTC ID
    let crtc_handle =
        control::crtc::Handle::from(NonZeroU32::new(pipeline.crtc_id)
            .ok_or("Invalid CRTC ID")?);

    // 6. Modeset
    if let Err(error) = card.set_crtc(crtc_handle,Some(framebuffer),(0, 0),&[connector_handle],Some(mode),) {
        let _ = card.destroy_framebuffer(framebuffer);
        return Err(error.into());
    }

    println!("DRM Modeset successful!");

    Ok(framebuffer)
}