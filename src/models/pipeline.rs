use serde::Serialize;

use super::{
    encoder::EncoderInfo,
    crtc::CrtcInfo,
    plane::PlaneInfo,
    display::DisplayInfo,
};

#[derive(Serialize)]
pub struct PipelineInfo {
    pub displays: Vec<DisplayInfo>,
    pub encoders: Vec<EncoderInfo>,
    pub crtcs: Vec<CrtcInfo>,
    pub planes: Vec<PlaneInfo>,
    pub plane_type: Option<String>,
}
#[derive(Serialize)]
pub struct DisplayPipeline {
    pub connector_id: u32,
    pub encoder_id: u32,
    pub crtc_id: u32,
    pub primary_plane_id: u32,
}