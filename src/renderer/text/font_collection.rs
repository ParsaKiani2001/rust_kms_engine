use super::font::Font;

pub struct FontCollection {
     pub(super) fonts: Vec<Font>,
}

impl FontCollection {
    pub fn new() -> Self {
        Self {
            fonts: Vec::new(),
        }
    }
    pub fn primary_index(&self) -> Option<usize> {
    if self.fonts.is_empty() {
        None
    } else {
        Some(0)
    }
}

pub fn font_at(&self, index: usize) -> Option<&Font> {
    self.fonts.get(index)
}

pub fn find_font_index(&self, character: char) -> Option<usize> {
    self.fonts
        .iter()
        .position(|font| font.supports_character(character))
}

    pub fn add(&mut self, font: Font) {
        self.fonts.push(font);
    }

    pub fn get(&self, character: char) -> Option<&Font> {
        self.fonts
            .iter()
            .find(|font| font.supports_character(character))
    }

    pub fn primary(&self) -> Option<&Font> {
        self.fonts.first()
    }

    pub fn len(&self) -> usize {
        self.fonts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.fonts.is_empty()
    }
}

impl Default for FontCollection {
    fn default() -> Self {
        Self::new()
    }
}