use serde::Serialize;

#[derive(Serialize)]
pub struct EncoderInfo {
    pub id: u32,
    pub kind: String,
    pub current_crtc: Option<u32>,
    pub possible_crtcs: Vec<u32>,
}