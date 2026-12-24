use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon},
};
use gpui::{AnyElement, App, FontWeight, IntoElement, Pixels, SharedString, Svg};

use crate::{control::symbol, shot_elements::labelled_image};

pub struct Heart;

impl Heart {
    /// What a screen reader says of a filled heart.
    pub fn words(strings: &Strings) -> SharedString {
        text!(strings, Localizable, "Hearted").into_owned().into()
    }

    pub fn element(
        on: bool,
        size: Pixels,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let graphic = Self::graphic(on, size, theme);
        if on {
            labelled_image("heart", Self::words(strings), graphic, cx)
        } else {
            graphic.into_any_element()
        }
    }

    /// The heart with no name of its own, for a control whose name says the rating.
    pub fn graphic(on: bool, size: Pixels, theme: GpuiTheme) -> Svg {
        let icon = GpuiThemeIcon { size, weight: FontWeight::NORMAL };
        let (drawing, color) = if on {
            ("favorite.svg", theme.accent())
        } else {
            ("favorite_border.svg", theme.color(GpuiThemeColor::HAIRLINE_STRONG))
        };
        symbol(drawing, icon.symbol_size(), color)
    }
}
