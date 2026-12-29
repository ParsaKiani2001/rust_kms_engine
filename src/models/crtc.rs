use serde::Serialize;

#[derive(Serialize)]
pub struct CrtcInfo {
    pub id: u32,
    pub framebuffer_id: Option<u32>,
    pub position: (u32, u32),
    pub current_mode: Option<CurrentMode>,
}

#[derive(Serialize)]
pub struct CurrentMode {
    pub width: u32,
    pub height: u32,
    pub refresh_rate: u32,
}