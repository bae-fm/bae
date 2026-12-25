//! A section label of the person editor, or the row of its language control.

use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::shot_elements::shown_text;
use gpui::{
    div, AnyElement, App, InteractiveElement, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement, Styled, Window,
};

/// What a section of the person editor opens with.
pub enum EditSectionOpening {
    /// A label, which a screen reader reads as a heading.
    Title(SharedString),
    /// The control that switches the language of the fields under it, which is no heading.
    Language(AnyElement),
}

#[derive(IntoElement)]
pub struct GpuiEditSection {
    pub opening: EditSectionOpening,
    pub theme: GpuiTheme,
}

impl RenderOnce for GpuiEditSection {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        match self.opening {
            EditSectionOpening::Title(title) => GpuiThemeTextStyle::DETAIL
                .styled_div(true)
                .id(title.clone())
                .role(Role::Heading)
                .aria_label(title.clone())
                .mt(ThemeSpace::COMPACT)
                .text_color(self.theme.color(GpuiThemeColor::TEXT_TERTIARY))
                .child(shown_text(title, cx))
                .into_any_element(),
            EditSectionOpening::Language(control) => {
                div().flex().mt(ThemeSpace::GROUP).child(control).into_any_element()
            }
        }
    }
}
