use drm::control::{self, Device as ControlDevice};
use drm::Device;
use crate::backend::drm::device::DrmCard;

use crate::models::{
    display::{DisplayInfo, DisplayMode},
    encoder::EncoderInfo,
    crtc::{CrtcInfo, CurrentMode},
    plane::PlaneInfo,
    pipeline::PipelineInfo,
};

fn get_plane_type(
    card: &DrmCard,
    handle: drm::control::plane::Handle,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let properties = card.get_properties(handle)?;

    for (&id, &value) in properties.iter() {
        let property = card.get_property(id)?;

        let name = property.name().to_str().unwrap_or("");

        if name == "type" {
            let plane_type = if value == (drm::control::PlaneType::Primary as u64) {
                "Primary"
            } else if value == (drm::control::PlaneType::Overlay as u64) {
                "Overlay"
            } else if value == (drm::control::PlaneType::Cursor as u64) {
                "Cursor"
            } else {
                "Unknown"
            };

            return Ok(Some(plane_type.to_string()));
        }
    }
    Ok(None)
}

pub fn discover(
    card: &DrmCard,
) -> Result<PipelineInfo, Box<dyn std::error::Error>> {
    card.set_client_capability(drm::ClientCapability::UniversalPlanes,true,)?;
    let resources = card.resource_handles()?;

    let mut report = PipelineInfo {
        displays: Vec::new(),
        encoders: Vec::new(),
        crtcs: Vec::new(),
        planes: Vec::new(),
        plane_type:None
    };

    // -------------------------
    // Connectors
    // -------------------------

    for handle in resources.connectors() {
        let info = card.get_connector(*handle, false)?;
        let status = match info.state() {
            control::connector::State::Connected => "Connected",
            control::connector::State::Disconnected => "Disconnected",
            _ => "Unknown",
        };

        let modes = info.modes()
            .iter()
            .map(|mode| {
                let (width, height) = mode.size();

                DisplayMode {
                    width: width.into(),
                    height :height.into(),
                    refresh_rate: mode.vrefresh(),
                }
            })
            .collect();

        report.displays.push(DisplayInfo {
            id:u32::from(info.handle()),
            connector: format!("{:?}-{}",info.interface(),info.interface_id()),
            status: status.to_string(),
            modes,
            encoders: info.encoders().iter().map(|encoder| u32::from(*encoder)).collect(),
            current_encoder: info.current_encoder().map(u32::from),
        });

    }

    // -------------------------
    // Encoders
    // -------------------------

    for handle in resources.encoders() {

        let info = card.get_encoder(*handle)?;

        let possible_crtcs = resources
            .filter_crtcs(info.possible_crtcs())
            .iter()
            .map(|crtc| u32::from(*crtc))
            .collect();

        report.encoders.push(EncoderInfo {
            id: u32::from(info.handle()),
            kind: format!("{:?}", info.kind()),

            current_crtc: info.crtc()
                .map(u32::from),

            possible_crtcs,
        });
    }

    // -------------------------
    // CRTCs
    // -------------------------

    for handle in resources.crtcs() {

        let info = card.get_crtc(*handle)?;

        let current_mode = info.mode().map(|mode| {

            let (width, height) = mode.size();

            CurrentMode {
                width :width.into(),
                height :height.into(),
                refresh_rate: mode.vrefresh(),
            }
        });

        report.crtcs.push(CrtcInfo {
            id: u32::from(info.handle()),

            framebuffer_id: info.framebuffer()
                .map(u32::from),

            position: info.position(),

            current_mode,
        });
    }

    // -------------------------
    // Planes
    // -------------------------

    let plane_handles = card.plane_handles()?;

    for handle in plane_handles {

        let info = card.get_plane(handle)?;

        let possible_crtcs = resources
            .filter_crtcs(info.possible_crtcs())
            .iter()
            .map(|crtc| u32::from(*crtc))
            .collect();

        let supported_formats = info.formats()
            .iter()
            .map(|format| format!("{:#010X}", format))
            .collect();
        let plane_type = get_plane_type(card, handle)?;
        report.planes.push(PlaneInfo {
            id: u32::from(info.handle()),
            plane_type,
            current_crtc: info.crtc().map(u32::from),
            framebuffer_id: info.framebuffer().map(u32::from),
            possible_crtcs,
            supported_formats,
        });
    }

    Ok(report)
}