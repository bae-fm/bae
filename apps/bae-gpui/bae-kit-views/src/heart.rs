use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon},
};
use gpui::{AnyElement, App, FontWeight, IntoElement, Pixels, SharedString};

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
        let icon = GpuiThemeIcon { size, weight: FontWeight::NORMAL };
        if on {
            labelled_image(
                "heart",
                Self::words(strings),
                symbol("favorite.svg", icon.symbol_size(), theme.accent()),
                cx,
            )
        } else {
            symbol(
                "favorite_border.svg",
                icon.symbol_size(),
                theme.color(GpuiThemeColor::HAIRLINE_STRONG),
            )
            .into_any_element()
        }
    }
}
