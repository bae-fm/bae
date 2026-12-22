use std::{borrow::Cow, io};

use gpui::{
    font, prelude::FluentBuilder, Font, FontFallbacks, IntoElement, PlatformTextSystem, Styled,
};

use crate::theme::GpuiThemeTextStyle;

struct BundledFont {
    file: &'static str,
    family: &'static str,
    bytes: &'static [u8],
}

pub const TEXT_FAMILY: &str = GpuiThemeTextStyle::BODY.family;

macro_rules! font_bytes {
    ($file:literal) => {
        include_bytes!(concat!("../../../../generated/gpui/assets/Fonts/", $file))
    };
}

static INTER: BundledFont = BundledFont {
    file: "InterVariable.ttf",
    family: TEXT_FAMILY,
    bytes: font_bytes!("InterVariable.ttf"),
};

static FALLBACKS: &[BundledFont] = &[
    BundledFont {
        file: "NotoSansArabic.ttf",
        family: "Noto Sans Arabic",
        bytes: font_bytes!("NotoSansArabic.ttf"),
    },
    BundledFont {
        file: "NotoSansHebrew.ttf",
        family: "Noto Sans Hebrew",
        bytes: font_bytes!("NotoSansHebrew.ttf"),
    },
    BundledFont {
        file: "DroidSansMono.ttf",
        family: "Droid Sans Mono",
        bytes: font_bytes!("DroidSansMono.ttf"),
    },
];

/// Registers the shipped fonts before the app or test opens a window.
pub fn load_bundled_fonts(text: &dyn PlatformTextSystem) -> io::Result<()> {
    load_fonts(text, std::iter::once(&INTER).chain(FALLBACKS))
}

fn load_fonts<'a>(
    text: &dyn PlatformTextSystem,
    fonts: impl IntoIterator<Item = &'a BundledFont>,
) -> io::Result<()> {
    for bundled in fonts {
        if bundled.bytes.is_empty() {
            return Err(io::Error::new(io::ErrorKind::NotFound, bundled.file));
        }
        text.add_fonts(vec![Cow::Borrowed(bundled.bytes)])
            .map_err(|error| io::Error::other(format!("{}: {error}", bundled.file)))?;
        text.font_id(&font(bundled.family))
            .map_err(|error| io::Error::other(format!("{}: {error}", bundled.file)))?;
    }
    Ok(())
}

impl GpuiThemeTextStyle {
    /// Apply the theme's text metrics, with the bundled face when it loaded.
    pub fn apply_to<E: Styled + IntoElement>(&self, element: E, bundled_fonts: bool) -> E {
        element
            .text_size(self.size)
            .when_some(self.line_height, |element, height| element.line_height(height))
            .when(bundled_fonts, |element| element.font(self.font()))
    }

    pub fn font(&self) -> Font {
        let mut face = font(self.family);
        face.weight = self.weight;
        face.fallbacks = Some(FontFallbacks::from_fonts(
            FALLBACKS.iter().map(|fallback| fallback.family.to_owned()).collect(),
        ));
        face
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_bundled_font_names_its_file() {
        let text = gpui::NoopTextSystem::new();
        let missing = BundledFont { bytes: &[], ..INTER };
        let error = load_fonts(&text, [&missing]).unwrap_err();

        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert_eq!(error.to_string(), "InterVariable.ttf");
    }
}
