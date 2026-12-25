//! One section of credits: its heading over its rows.

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiThemeTextStyle, ThemeSpace},
    BridgeCreditsSection, BridgeWorksHeading,
};
use bae_gpui_bae_kit_views::shot_elements::{observed, shown_text, Role as ShotRole, Semantics};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, Div, ElementId, InteractiveElement,
    IntoElement, ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled,
    Window,
};

/// `view` with `content` at the side where the translation's text starts.
pub(crate) fn at_start(direction: TextDirection, view: Div, content: impl IntoElement) -> Div {
    let words = div().min_w_0().when(direction.is_rtl(), Styled::text_right);
    direction.row(view).child(words.child(content))
}

/// The cell of a row's name or of a work's title, `depth` parts deep: a part
/// stands in from the work it belongs to.
pub fn name_cell(direction: TextDirection, depth: u32, content: impl IntoElement) -> Div {
    let cell = direction.pad(div(), ThemeSpace::EDGE * depth as f32, px(0.));
    at_start(direction, cell, content)
}

/// A section of an album's Details or of a track's Credits, which a screen
/// reader reads as a group named by its heading.
#[derive(IntoElement)]
pub struct GpuiCreditSection {
    pub id: ElementId,
    pub title: SharedString,
    pub rows: Vec<AnyElement>,
    pub direction: TextDirection,
}

impl GpuiCreditSection {
    /// The words that head `section`.
    pub fn heading(section: &BridgeCreditsSection, strings: &Strings) -> SharedString {
        let heading = match section {
            BridgeCreditsSection::Musicians { .. } => text!(strings, Localizable, "Musicians"),
            BridgeCreditsSection::Production { .. } => text!(strings, Localizable, "Production"),
            BridgeCreditsSection::Other { .. } => text!(strings, Localizable, "Other"),
            BridgeCreditsSection::Works { heading: BridgeWorksHeading::Work, .. } => {
                text!(strings, Localizable, "Work")
            }
            BridgeCreditsSection::Works { heading: BridgeWorksHeading::Works, .. } => {
                text!(strings, Localizable, "Works")
            }
        };
        heading.into_owned().into()
    }
}

impl RenderOnce for GpuiCreditSection {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut semantics = Semantics::new(ShotRole::Other, "Group");
        semantics.label = Some(self.title.to_string());
        let section = div()
            .id(self.id)
            .role(Role::Group)
            .aria_label(self.title.clone())
            .flex()
            .flex_col()
            .child(at_start(
                self.direction,
                GpuiThemeTextStyle::HEADING.styled_div(true).pb(ThemeSpace::RELATED),
                shown_text(self.title, cx),
            ))
            .children(self.rows);
        observed(section, semantics, cx)
    }
}
