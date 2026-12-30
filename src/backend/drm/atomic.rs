use drm::control::{
    self,
    Device as ControlDevice,
    atomic::AtomicModeReq,
    property::Value,
    AtomicCommitFlags,
};

use crate::backend::drm::device::DrmCard;

pub struct PlaneProperties {
    fb_id: control::property::Handle,
    crtc_id: control::property::Handle,

    src_x: control::property::Handle,
    src_y: control::property::Handle,
    src_w: control::property::Handle,
    src_h: control::property::Handle,

    crtc_x: control::property::Handle,
    crtc_y: control::property::Handle,
    crtc_w: control::property::Handle,
    crtc_h: control::property::Handle,
}

impl PlaneProperties {
    pub fn new(
        card: &DrmCard,
        plane: control::plane::Handle,
    ) -> Result<Self, Box<dyn std::error::Error>> {

        let properties = card.get_properties(plane)?;

        let mut fb_id = None;
        let mut crtc_id = None;

        let mut src_x = None;
        let mut src_y = None;
        let mut src_w = None;
        let mut src_h = None;

        let mut crtc_x = None;
        let mut crtc_y = None;
        let mut crtc_w = None;
        let mut crtc_h = None;

        for (&id, _) in properties.iter() {
            let property = card.get_property(id)?;

            match property.name().to_str()? {
                "FB_ID" => fb_id = Some(id),
                "CRTC_ID" => crtc_id = Some(id),

                "SRC_X" => src_x = Some(id),
                "SRC_Y" => src_y = Some(id),
                "SRC_W" => src_w = Some(id),
                "SRC_H" => src_h = Some(id),

                "CRTC_X" => crtc_x = Some(id),
                "CRTC_Y" => crtc_y = Some(id),
                "CRTC_W" => crtc_w = Some(id),
                "CRTC_H" => crtc_h = Some(id),

                _ => {}
            }
        }

        Ok(Self {
            fb_id: fb_id.ok_or("FB_ID not found")?,
            crtc_id: crtc_id.ok_or("CRTC_ID not found")?,

            src_x: src_x.ok_or("SRC_X not found")?,
            src_y: src_y.ok_or("SRC_Y not found")?,
            src_w: src_w.ok_or("SRC_W not found")?,
            src_h: src_h.ok_or("SRC_H not found")?,

            crtc_x: crtc_x.ok_or("CRTC_X not found")?,
            crtc_y: crtc_y.ok_or("CRTC_Y not found")?,
            crtc_w: crtc_w.ok_or("CRTC_W not found")?,
            crtc_h: crtc_h.ok_or("CRTC_H not found")?,
        })
    }
}

pub fn commit_primary_plane(
    card: &DrmCard,
    plane: control::plane::Handle,
    crtc: control::crtc::Handle,
    framebuffer: control::framebuffer::Handle,
    width: u32,
    height: u32,
    props: &PlaneProperties,
    initialized: bool,
) -> Result<(), Box<dyn std::error::Error>> {

    let mut request = AtomicModeReq::new();

    // Update framebuffer every frame
    request.add_property(
        plane,
        props.fb_id,
        Value::Framebuffer(Some(framebuffer)),
    );

    // Configure plane only on first frame
    if !initialized {
        request.add_property(
            plane,
            props.crtc_id,
            Value::CRTC(Some(crtc)),
        );

        request.add_property(
            plane,
            props.src_x,
            Value::UnsignedRange(0),
        );

        request.add_property(
            plane,
            props.src_y,
            Value::UnsignedRange(0),
        );

        request.add_property(
            plane,
            props.src_w,
            Value::UnsignedRange((width as u64) << 16),
        );

        request.add_property(
            plane,
            props.src_h,
            Value::UnsignedRange((height as u64) << 16),
        );

        request.add_property(
            plane,
            props.crtc_x,
            Value::SignedRange(0),
        );

        request.add_property(
            plane,
            props.crtc_y,
            Value::SignedRange(0),
        );

        request.add_property(
            plane,
            props.crtc_w,
            Value::UnsignedRange(width as u64),
        );

        request.add_property(
            plane,
            props.crtc_h,
            Value::UnsignedRange(height as u64),
        );
    }

    let flags = if initialized {
        AtomicCommitFlags::empty()
    } else {
        AtomicCommitFlags::ALLOW_MODESET
    };

    card.atomic_commit(flags, request)?;

    Ok(())
}