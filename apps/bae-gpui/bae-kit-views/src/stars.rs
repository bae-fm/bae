use bae_gpui_bae_kit::{
    bridge_words::StarsNumber,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeStars,
};
use gpui::{div, svg, AnyElement, App, ParentElement, Pixels, Rgba, Styled, Svg};

use crate::shot_elements::labelled_image;

pub enum Stars {
    Scale(Option<BridgeStars>),
    Number(BridgeStars),
}

impl Stars {
    /// The width of five stars of `side`, which a slot keeps while it shows none.
    pub fn scale_width(side: Pixels) -> Pixels {
        side * 5. + ThemeSpace::LINE * 4.
    }

    pub fn element(
        self,
        side: Pixels,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let direction = TextDirection::translated(strings);
        let rating = match self {
            Self::Scale(rating) => rating,
            Self::Number(rating) => Some(rating),
        }
        .as_ref()
        .map_or(0, StarsNumber::number);
        let label = if rating == 0 {
            text!(strings, Localizable, "Not rated")
        } else {
            text!(strings, Localizable, "%lld of 5 stars", rating)
        };
        let row = direction.row(div()).items_center().gap(ThemeSpace::LINE);
        let graphic = match self {
            Self::Scale(_) => row.children((1..=5).map(|index| {
                let filled = index <= rating;
                let color = if filled {
                    theme.accent()
                } else {
                    theme.color(GpuiThemeColor::HAIRLINE_STRONG)
                };
                star(filled, side, color)
            })),
            Self::Number(_) => {
                let style = GpuiThemeTextStyle::BODY;
                let number = strings.ungrouped_integer(i128::from(rating));
                row.font(style.font_for(strings.locales().translation()))
                    .text_size(style.size)
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(direction.line(&number))
                    .child(star(true, side, theme.accent()))
            }
        };
        labelled_image("rating", label.into(), graphic, cx)
    }
}

fn star(filled: bool, side: Pixels, color: Rgba) -> Svg {
    let bytes: &[u8] = if filled {
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path stroke="black" stroke-width="1.5" stroke-linejoin="round" d="M12 2l2.9 6.6 7.1.6-5.4 4.7 1.6 7L12 17.3 5.8 20.9l1.6-7L2 9.2l7.1-.6z"/></svg>"#
    } else {
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="none" stroke="black" stroke-width="1.5" stroke-linejoin="round" d="M12 2l2.9 6.6 7.1.6-5.4 4.7 1.6 7L12 17.3 5.8 20.9l1.6-7L2 9.2l7.1-.6z"/></svg>"#
    };
    svg().data(bytes).size(side).text_color(color).flex_none()
}
