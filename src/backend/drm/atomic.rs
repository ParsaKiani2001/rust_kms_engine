
use drm::control::{
    self,
    Device as ControlDevice,
    atomic::AtomicModeReq,
    property::Value,
    AtomicCommitFlags,
};

use crate::backend::drm::device::DrmCard;

fn find_property(
    card: &DrmCard,
    plane: control::plane::Handle,
    property_name: &str,
) -> Result<control::property::Info, Box<dyn std::error::Error>> {

    let properties = card.get_properties(plane)?;

    for (&id, _) in properties.iter() {
        let property = card.get_property(id)?;

        if property.name().to_str()? == property_name {
            return Ok(property);
        }
    }

    Err(format!("Property not found: {}", property_name).into())
}

pub fn commit_primary_plane(
    card: &DrmCard,
    plane: control::plane::Handle,
    crtc: control::crtc::Handle,
    framebuffer: control::framebuffer::Handle,
    width: u32,
    height: u32,
) -> Result<(), Box<dyn std::error::Error>> {

    let mut request = AtomicModeReq::new();

    let fb_id = find_property(card, plane, "FB_ID")?;
    let crtc_id = find_property(card, plane, "CRTC_ID")?;

    let src_x = find_property(card, plane, "SRC_X")?;
    let src_y = find_property(card, plane, "SRC_Y")?;
    let src_w = find_property(card, plane, "SRC_W")?;
    let src_h = find_property(card, plane, "SRC_H")?;

    let crtc_x = find_property(card, plane, "CRTC_X")?;
    let crtc_y = find_property(card, plane, "CRTC_Y")?;
    let crtc_w = find_property(card, plane, "CRTC_W")?;
    let crtc_h = find_property(card, plane, "CRTC_H")?;

    request.add_property(
        plane,
        fb_id.handle(),
        Value::Framebuffer(Some(framebuffer)),
    );

    request.add_property(
        plane,
        crtc_id.handle(),
        Value::CRTC(Some(crtc)),
    );

    request.add_property(plane, src_x.handle(), Value::UnsignedRange(0));
    request.add_property(plane, src_y.handle(), Value::UnsignedRange(0));

    request.add_property(
        plane,
        src_w.handle(),
        Value::UnsignedRange((width as u64) << 16),
    );

    request.add_property(
        plane,
        src_h.handle(),
        Value::UnsignedRange((height as u64) << 16),
    );

    request.add_property(plane, crtc_x.handle(), Value::SignedRange(0));
    request.add_property(plane, crtc_y.handle(), Value::SignedRange(0));

    request.add_property(
        plane,
        crtc_w.handle(),
        Value::UnsignedRange(width as u64),
    );

    request.add_property(
        plane,
        crtc_h.handle(),
        Value::UnsignedRange(height as u64),
    );

    card.atomic_commit(
    AtomicCommitFlags::ALLOW_MODESET,
    request,
)?;
    Ok(())
}
