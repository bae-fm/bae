use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::shot_elements::shown_text;
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, Div, IntoElement, ParentElement,
    SharedString, Styled,
};

/// Center the words and actions a pane offers while it has no content to show.
pub struct GpuiContentUnavailable {
    pub title: SharedString,
    pub description: Option<SharedString>,
    pub actions: Vec<AnyElement>,
}

impl GpuiContentUnavailable {
    /// The row that lays out a pane's actions, which a view among the actions also uses for
    /// buttons of its own.
    pub fn actions_row() -> Div {
        div().flex().flex_wrap().justify_center().gap(ThemeSpace::EDGE + ThemeSpace::HAIRLINE)
    }

    /// The body of a window beside the main one while no library is open, where
    /// `description` says what to open a library for.
    pub fn no_library_loaded(
        description: SharedString,
        strings: &Strings,
        theme: GpuiTheme,
        cx: &App,
    ) -> Div {
        let unavailable = Self {
            title: text!(strings, Localizable, "No library loaded").into_owned().into(),
            description: Some(description),
            actions: Vec::new(),
        };
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .items_center()
            .justify_center()
            .child(unavailable.element(theme, cx))
    }

    pub fn element(self, theme: GpuiTheme, cx: &App) -> impl IntoElement {
        let has_description = self.description.is_some();
        let has_actions = !self.actions.is_empty();
        div()
            .size_full()
            .flex_1()
            .min_h(px(240.))
            .flex()
            .flex_col()
            .justify_center()
            .items_center()
            .gap(ThemeSpace::COMPACT)
            .px(ThemeSpace::EDGE)
            .text_center()
            .when(!has_actions, |pane| {
                let padding = if has_description {
                    ThemeSpace::COMPACT + ThemeSpace::GROUP
                } else {
                    ThemeSpace::COMPACT
                };
                pane.pb(padding)
            })
            .child(
                GpuiThemeTextStyle::CONTENT_TITLE
                    .styled_div(true)
                    .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
                    .child(shown_text(self.title, cx)),
            )
            .children(self.description.map(|description| {
                GpuiThemeTextStyle::BODY
                    .styled_div(true)
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shown_text(description, cx))
            }))
            .when(has_actions, |pane| {
                let actions = Self::actions_row().children(self.actions);
                if has_description {
                    // An empty box before the buttons insets them from the side they start at.
                    let inset = div().flex_none().w(ThemeSpace::FIELD_INSET + ThemeSpace::HAIRLINE);
                    pane.child(div().flex().mt(ThemeSpace::GROUP).child(inset).child(actions))
                } else {
                    pane.child(actions)
                }
            })
    }
}
