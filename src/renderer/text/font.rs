
use std::fs;
use std::path::Path;

use fontdue::{Font as FontdueFont, FontSettings};
use ttf_parser::{Face, GlyphId};

pub struct Font {
    rasterizer: FontdueFont,
    units_per_em: u16,
    glyph_count: u16,
    data: Vec<u8>
}

impl Font {
    pub fn load<P: AsRef<Path>>(
        path: P,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let data = fs::read(path)?;
        let shaping_data = data.clone();
        let face = Face::parse(&data, 0)?;

        let units_per_em = face.units_per_em();
        let glyph_count = face.number_of_glyphs();

        let rasterizer = FontdueFont::from_bytes(
            data,
            FontSettings::default(),
        )
        .map_err(|error| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                error.to_string(),
            )
        })?;

        Ok(Self {
            rasterizer,
            units_per_em,
            data: shaping_data,
            glyph_count,
        })
    }

    pub(crate) fn data(&self) -> &[u8] {
    self.data.as_slice()
}

    pub fn units_per_em(&self) -> u16 {
        self.units_per_em
    }

    pub fn glyph_count(&self) -> u16 {
        self.glyph_count
    }

   pub fn glyph_index(&self, character: char) -> Option<GlyphId> {
    let index = self.rasterizer.lookup_glyph_index(character);

    if index == 0 {
        None
    } else {
        Some(GlyphId(index))
    }
}

    pub(crate) fn rasterizer(&self) -> &FontdueFont {
        &self.rasterizer
    }
    pub fn supports_character(&self, character: char) -> bool {
    self.glyph_index(character).is_some()
}
}
