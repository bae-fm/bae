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

static SYMBOLS: &[(&str, &[u8])] = symbols!("close.svg", "crop_square.svg", "remove.svg");

pub struct GpuiAssets;

impl AssetSource for GpuiAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(SYMBOLS.iter().find(|(name, _)| *name == path).map(|(_, bytes)| Cow::Borrowed(*bytes)))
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
