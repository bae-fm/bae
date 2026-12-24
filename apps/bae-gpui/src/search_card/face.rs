//! The card's face, which the shots also draw.

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, ThemeRadius, ThemeSpace},
};
use bae_gpui_bae_kit_views::css_shadow;
use bae_gpui_components::GpuiContentUnavailable;
use gpui::{div, px, App, Div, IntoElement, ParentElement, Pixels, Styled};

pub(super) const WIDTH: Pixels = px(440.);
/// The tallest the card is with results, its padding included.
const RESULTS_HEIGHT: Pixels = px(455.);
/// The height of the card that says nothing matches.
const NO_MATCHES_HEIGHT: Pixels = px(240.);

/// The tallest the card's list is before it scrolls.
pub(super) fn list_height() -> Pixels {
    RESULTS_HEIGHT - ThemeSpace::RELATED * 2.
}

/// The width of each row of the card's list.
pub(super) fn row_width() -> Pixels {
    WIDTH - ThemeSpace::RELATED * 2.
}

/// The card with nothing in it.
pub fn search_card_face(theme: GpuiTheme) -> Div {
    div()
        .relative()
        .w(WIDTH)
        .flex()
        .flex_col()
        .rounded(ThemeRadius::CARD)
        .bg(theme.surfaces().elevated)
        .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
        .shadow(vec![css_shadow(theme.color(GpuiThemeColor::SHADOW), px(6.), px(12.), px(0.))])
        // The hairline around the card, which takes no room from its contents.
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded(ThemeRadius::CARD)
                .border_1()
                .border_color(theme.color(GpuiThemeColor::HAIRLINE)),
        )
}

/// The card around `results`.
pub fn search_card_results(results: impl IntoElement, theme: GpuiTheme) -> Div {
    search_card_face(theme).p(ThemeSpace::RELATED).child(results)
}

/// The card of a search that found nothing.
pub fn search_card_no_matches(strings: &Strings, theme: GpuiTheme, cx: &App) -> Div {
    let unavailable = GpuiContentUnavailable {
        title: text!(strings, Localizable, "No matches").into_owned().into(),
        description: None,
        actions: Vec::new(),
    };
    search_card_face(theme).h(NO_MATCHES_HEIGHT).child(unavailable.element(theme, cx))
}
