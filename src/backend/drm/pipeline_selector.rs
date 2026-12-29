use crate::models::pipeline::{
    PipelineInfo,
    DisplayPipeline,
};

const XRGB8888: &str = "0x34325258";

pub fn selecting(
    info: &PipelineInfo,
) -> Result<DisplayPipeline, String> {

    // 1. Find connected display
    let display = info.displays
        .iter()
        .find(|display| display.status == "Connected")
        .ok_or("No connected display found")?;

    // 2. Find compatible encoder
    let encoder = display.encoders
        .iter()
        .filter_map(|encoder_id| {
            info.encoders.iter()
                .find(|encoder| encoder.id == *encoder_id)
        })
        .find(|encoder| !encoder.possible_crtcs.is_empty())
        .ok_or("No compatible encoder found")?;

    // 3. Find compatible CRTC
    let crtc_id = encoder.current_crtc
        .filter(|id| encoder.possible_crtcs.contains(id))
        .or_else(|| encoder.possible_crtcs.first().copied())
        .ok_or("No compatible CRTC found")?;

    // Ensure CRTC exists in our discovery report
    if !info.crtcs.iter().any(|crtc| crtc.id == crtc_id) {
        return Err("Selected CRTC does not exist".into());
    }

    // 4. Find compatible Primary Plane
    let plane = info.planes
        .iter()
        .find(|plane| {
            plane.plane_type.as_deref() == Some("Primary")
                && plane.possible_crtcs.contains(&crtc_id)
                && plane.supported_formats.iter()
                    .any(|format| format == XRGB8888)
        })
        .ok_or("No compatible Primary Plane with XRGB8888 found")?;

    // 5. Build pipeline
    Ok(DisplayPipeline {
        connector_id: display.id,
        encoder_id: encoder.id,
        crtc_id,
        primary_plane_id: plane.id,
    })
}