use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::{shot_elements::shown_text, WindowAction};
use bae_gpui_components::GpuiLinkText;
use gpui::{
    div, prelude::FluentBuilder, px, App, ElementId, InteractiveElement, IntoElement,
    ParentElement, Role, SharedString, StatefulInteractiveElement, Styled,
};

/// A page's section heading: the title, how many the section lists, and *See all*
/// at its end when the section lists more than the page shows.
pub struct GpuiListHeading {
    pub title: SharedString,
    /// The number, already written for the language.
    pub count: Option<SharedString>,
    pub see_all: Option<ListHeadingSeeAll>,
    pub direction: TextDirection,
}

/// The link at a heading's end that opens the whole list.
pub struct ListHeadingSeeAll {
    pub id: ElementId,
    pub label: SharedString,
    pub open: WindowAction,
}

impl GpuiListHeading {
    pub fn element(self, theme: GpuiTheme, cx: &App) -> impl IntoElement {
        let Self { title, count, see_all, direction } = self;
        let heading = GpuiThemeTextStyle::HEADING.styled_div(true);
        // The title alone is the heading; the count is a text of its own after it.
        let title = div()
            .id(title.clone())
            .role(Role::Heading)
            .aria_label(title.clone())
            .child(shown_text(title, cx));
        heading
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .w_full()
            .flex()
            .items_baseline()
            .pt(ThemeSpace::INLINE)
            .child(title)
            .when_some(count, |heading, count| {
                heading.child(
                    direction
                        .margin(div(), ThemeSpace::RELATED, px(0.))
                        .font_weight(GpuiThemeTextStyle::BODY.weight)
                        .text_color(theme.color(GpuiThemeColor::TEXT_TERTIARY))
                        .child(shown_text(count, cx)),
                )
            })
            .when_some(see_all, |heading, see_all| {
                let link = GpuiLinkText {
                    id: see_all.id,
                    text: see_all.label,
                    tint: Some(theme.accent()),
                    theme,
                    open: see_all.open,
                };
                heading
                    .child(div().flex_1())
                    .child(GpuiThemeTextStyle::DETAIL.styled_div(true).flex_none().child(link))
            })
    }
}
