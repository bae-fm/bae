use bae_gpui_bae_kit::{
    bridge_words::StarsNumber,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeStars,
};
use gpui::{
    div, px, svg, AnyElement, App, Div, ParentElement, Pixels, Rgba, SharedString, Styled, Svg,
};

use crate::shot_elements::labelled_image;

const MENU_STAR: Pixels = px(11.);

pub enum Stars {
    Scale(Option<BridgeStars>),
    Number(BridgeStars),
}

impl Stars {
    /// The width of five stars of `side`, which a slot keeps while it shows none.
    pub fn scale_width(side: Pixels) -> Pixels {
        side * 5. + ThemeSpace::LINE * 4.
    }

    /// What a screen reader says of a rating of `rating` stars.
    pub fn words(rating: u8, strings: &Strings) -> SharedString {
        if rating == 0 {
            text!(strings, Localizable, "Not rated").into_owned().into()
        } else {
            text!(strings, Localizable, "%lld of 5 stars", rating).into_owned().into()
        }
    }

    /// How many stars these are, zero for an unrated scale.
    fn number(&self) -> u8 {
        match self {
            Self::Scale(rating) => rating.as_ref().map_or(0, StarsNumber::number),
            Self::Number(rating) => StarsNumber::number(rating),
        }
    }

    pub fn element(
        self,
        side: Pixels,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let label = Self::words(self.number(), strings);
        labelled_image("rating", label, self.graphic(side, theme, strings), cx)
    }

    /// The stars with no name of their own, for a control whose name says the rating.
    pub fn graphic(self, side: Pixels, theme: GpuiTheme, strings: &Strings) -> Div {
        let direction = TextDirection::translated(strings);
        let rating = self.number();
        let row = direction.row(div()).items_center().gap(ThemeSpace::LINE);
        match self {
            Self::Scale(_) => {
                let empty = theme.color(GpuiThemeColor::HAIRLINE_STRONG);
                scale(row, rating, side, theme.accent(), empty)
            }
            Self::Number(_) => {
                let style = GpuiThemeTextStyle::BODY;
                let number = strings.ungrouped_integer(i128::from(rating));
                row.font(style.font_for(strings.locales().translation()))
                    .text_size(style.size)
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(direction.line(&number))
                    .child(star(true, side, theme.accent()))
            }
        }
    }
}

/// The stars of a menu line, which take the line's ink while the highlight is
/// on it, where the accent would not show.
pub(crate) fn menu_line_stars(rating: BridgeStars, highlighted: bool, theme: GpuiTheme) -> Div {
    let (filled, empty) = if highlighted {
        let ink = theme.color(GpuiThemeColor::ON_FILL);
        (ink, theme.color(GpuiThemeColor::ON_FILL_SECONDARY))
    } else {
        (theme.accent(), theme.color(GpuiThemeColor::HAIRLINE_STRONG))
    };
    let row = div().flex().items_center().gap(ThemeSpace::LINE);
    scale(row, StarsNumber::number(&rating), MENU_STAR, filled, empty)
}

/// Five stars in `row`, the first `rating` of them filled.
fn scale(row: Div, rating: u8, side: Pixels, filled: Rgba, empty: Rgba) -> Div {
    row.children((1..=5).map(|index| {
        let lit = index <= rating;
        star(lit, side, if lit { filled } else { empty })
    }))
}

fn star(filled: bool, side: Pixels, color: Rgba) -> Svg {
    let bytes: &[u8] = if filled {
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path stroke="black" stroke-width="1.5" stroke-linejoin="round" d="M12 2l2.9 6.6 7.1.6-5.4 4.7 1.6 7L12 17.3 5.8 20.9l1.6-7L2 9.2l7.1-.6z"/></svg>"#
    } else {
        br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="none" stroke="black" stroke-width="1.5" stroke-linejoin="round" d="M12 2l2.9 6.6 7.1.6-5.4 4.7 1.6 7L12 17.3 5.8 20.9l1.6-7L2 9.2l7.1-.6z"/></svg>"#
    };
    svg().data(bytes).size(side).text_color(color).flex_none()
}
