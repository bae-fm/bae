//! The embedded drawing assets for GPUI views.

use std::borrow::Cow;

use gpui::{AssetSource, SharedString};

macro_rules! symbols {
    ($($file:literal),+ $(,)?) => {
        &[$(($file, include_bytes!(concat!(
            "../../../../generated/gpui/assets/Symbols/", $file
        )))),+]
    };
}

static SYMBOLS: &[(&str, &[u8])] = symbols!(
    "check.svg",
    "chevron_left.svg",
    "chevron_right.svg",
    "close.svg",
    "content_copy.svg",
    "crop_square.svg",
    "error.svg",
    "expand_less.svg",
    "expand_more.svg",
    "info.svg",
    "keyboard_arrow_down.svg",
    "remove.svg",
    "shuffle.svg"
);

pub fn symbol_bytes(path: &str) -> Option<&'static [u8]> {
    SYMBOLS.iter().find(|(name, _)| *name == path).map(|(_, bytes)| *bytes)
}

pub struct GpuiAssets;

impl AssetSource for GpuiAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(symbol_bytes(path).map(Cow::Borrowed))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(SYMBOLS
            .iter()
            .map(|(name, _)| *name)
            .filter(|name| name.starts_with(path))
            .map(SharedString::from)
            .collect())
    }
}
