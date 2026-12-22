use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon},
};
use gpui::{AnyElement, App, FontWeight, IntoElement, Pixels};

use crate::{control::symbol, shot_elements::labelled_image};

pub struct Heart;

impl Heart {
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
                text!(strings, Localizable, "Hearted").into(),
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
