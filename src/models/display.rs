use serde::Serialize;
#[derive(Serialize)]
pub struct DisplayInfo{
    pub id: u32,
    pub connector: String,
    pub status: String,
    pub current_encoder: Option<u32>,
    pub encoders: Vec<u32>,
    pub modes: Vec<DisplayMode>,
}
#[derive(Serialize)]
pub struct DisplayMode{
    pub width:u32,pub height:u32,pub refresh_rate:u32
}