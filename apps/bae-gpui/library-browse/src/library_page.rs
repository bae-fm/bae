use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiTheme, ThemeRadius, ThemeSpace},
};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, IntoElement, ParentElement, Pixels, Styled,
};

/// Where a page's card is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LibraryPagePlace {
    /// Beside the artists or composers list.
    BesideList,
    /// Alone in the Library's column, under its heading.
    InPlace,
}

/// A person's or a work's page as the Library shows it: a card on the window's
/// background that takes the height it gets.
#[derive(Clone, Copy)]
pub struct GpuiLibraryPage {
    pub place: LibraryPagePlace,
    pub theme: GpuiTheme,
    pub direction: TextDirection,
}

/// The widest the Library's column grows. A card opened in place grows to it with its two
/// outer gaps.
pub(crate) const WIDEST_COLUMN: Pixels = px(1240.);

impl GpuiLibraryPage {
    /// The padding a page gives its scrolled content, so that rows scroll to
    /// the card's edge.
    pub const INSET: Pixels = ThemeSpace::SECTION;

    pub fn element(self, content: impl IntoElement) -> AnyElement {
        let card = div()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded(ThemeRadius::PANEL)
            .bg(self.theme.surfaces().surface)
            .child(content);
        div()
            .size_full()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .pb(ThemeSpace::SECTION)
            .map(|frame| match self.place {
                LibraryPagePlace::BesideList => {
                    self.direction.pad(frame, ThemeSpace::HAIRLINE, ThemeSpace::SECTION).child(card)
                }
                LibraryPagePlace::InPlace => frame
                    .items_center()
                    .px(ThemeSpace::SECTION)
                    .child(card.max_w(WIDEST_COLUMN - ThemeSpace::SECTION * 2.)),
            })
            .into_any_element()
    }
}
