use std::{
    borrow::Cow,
    io,
    sync::{Arc, LazyLock},
};

use gpui::{
    div, font, prelude::FluentBuilder, App, Div, Font, FontFallbacks, FontFeatures, Pixels,
    PlatformTextSystem, Styled,
};

use crate::theme::GpuiThemeTextStyle;

struct BundledFont {
    file: &'static str,
    family: &'static str,
    bytes: &'static [u8],
}

pub const TEXT_FAMILY: &str = GpuiThemeTextStyle::BODY.family;
/// The bundled face whose characters share one width.
pub const MONOSPACE_FAMILY: &str = "Droid Sans Mono";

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

static INTER_ITALIC: BundledFont = BundledFont {
    file: "InterVariable-Italic.ttf",
    family: TEXT_FAMILY,
    bytes: font_bytes!("InterVariable-Italic.ttf"),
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
        family: MONOSPACE_FAMILY,
        bytes: font_bytes!("DroidSansMono.ttf"),
    },
];

// Noto CJK uses the regional faces distributed with Google Fonts at
// ba5b6e57f9ba58c967fbe54dafb5eaa12fcc77c9.
static CJK: &[BundledFont] = &[
    BundledFont {
        file: "NotoSansSC.ttf",
        family: "Noto Sans SC",
        bytes: font_bytes!("NotoSansSC.ttf"),
    },
    BundledFont {
        file: "NotoSansTC.ttf",
        family: "Noto Sans TC",
        bytes: font_bytes!("NotoSansTC.ttf"),
    },
    BundledFont {
        file: "NotoSansJP.ttf",
        family: "Noto Sans JP",
        bytes: font_bytes!("NotoSansJP.ttf"),
    },
    BundledFont {
        file: "NotoSansKR.ttf",
        family: "Noto Sans KR",
        bytes: font_bytes!("NotoSansKR.ttf"),
    },
];

fn bundled_fonts() -> impl Iterator<Item = &'static BundledFont> {
    [&INTER, &INTER_ITALIC].into_iter().chain(FALLBACKS).chain(CJK)
}

/// Registers the shipped fonts before the app or test opens a window.
pub fn load_bundled_fonts(text: &dyn PlatformTextSystem) -> io::Result<()> {
    load_fonts(text, bundled_fonts())
}

/// The shipped font files, for code that shapes text outside GPUI.
pub fn bundled_font_files() -> impl Iterator<Item = &'static [u8]> {
    bundled_fonts().map(|bundled| bundled.bytes)
}

/// The families that draw what Inter lacks, in order, with `translation`'s regional CJK face
/// first among the CJK faces.
pub fn fallback_families(translation: &str) -> impl Iterator<Item = &'static str> {
    let region = match translation {
        "zh-Hans" => Some("Noto Sans SC"),
        "zh-Hant" => Some("Noto Sans TC"),
        "ja" => Some("Noto Sans JP"),
        "ko" => Some("Noto Sans KR"),
        _ => None,
    };
    FALLBACKS.iter().map(|fallback| fallback.family).chain(region).chain(
        CJK.iter().map(|fallback| fallback.family).filter(move |family| Some(*family) != region),
    )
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
        text.font_id(&platform_font(bundled.family))
            .map_err(|error| io::Error::other(format!("{}: {error}", bundled.file)))?;
    }
    Ok(())
}

fn platform_font(family: &'static str) -> Font {
    // DirectWrite groups optical sizes into separate families. The bundled
    // Inter font names its default optical size (14) "Text" in its STAT table.
    if cfg!(windows) && family == "Inter Variable" {
        font("Inter Variable Text")
    } else {
        font(family)
    }
}

impl GpuiThemeTextStyle {
    /// Create a div with the theme's text metrics and the bundled face when it loaded.
    pub fn styled_div(&self, bundled_fonts: bool) -> Div {
        div()
            .text_size(self.size)
            .when_some(self.line_height, |element, height| element.line_height(height))
            .when(bundled_fonts, |element| element.font(self.font()))
    }

    /// How far below the middle of its line a text of the style at `size` has
    /// its baseline. GPUI lays out no baselines, so a caller that sets two
    /// sizes on one baseline moves one by the difference.
    pub fn baseline_below_middle(&self, size: Pixels, cx: &App) -> Pixels {
        let text = cx.text_system();
        let font = text.resolve_font(&self.font());
        // Half the difference of the ascent and the descent, whichever sign
        // the platform's font metrics give the descent.
        (text.ascent(font, size) - text.descent(font, size).abs()) / 2.
    }

    pub fn font(&self) -> Font {
        self.font_for("en")
    }

    pub fn tabular_font(&self) -> Font {
        self.tabular_font_for("en")
    }

    /// The style's font in `translation`'s faces, with digits of one width.
    pub fn tabular_font_for(&self, translation: &str) -> Font {
        static TABULAR: LazyLock<FontFeatures> =
            LazyLock::new(|| FontFeatures(Arc::new(vec![("tnum".into(), 1)])));
        let mut font = self.font_for(translation);
        font.features = TABULAR.clone();
        font
    }

    /// Keep Inter first and use the translation's regional CJK face first among CJK fallbacks.
    pub fn font_for(&self, translation: &str) -> Font {
        let mut face = platform_font(self.family);
        face.weight = self.weight;
        let fallbacks = fallback_families(translation).map(str::to_owned).collect();
        face.fallbacks = Some(FontFallbacks::from_fonts(fallbacks));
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
