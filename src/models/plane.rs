use serde::Serialize;

#[derive(Serialize)]
pub struct PlaneInfo {
    pub id: u32,
    pub plane_type: Option<String>,
    pub current_crtc: Option<u32>,
    pub framebuffer_id: Option<u32>,
    pub possible_crtcs: Vec<u32>,
    pub supported_formats: Vec<String>,
}