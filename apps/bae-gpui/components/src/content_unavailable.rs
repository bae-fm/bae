use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::shot_elements::labelled_text;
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
            .child(labelled_text(
                "content-unavailable-title",
                self.title,
                GpuiThemeTextStyle::CONTENT_TITLE
                    .styled_div(true)
                    .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY)),
                cx,
            ))
            .children(self.description.map(|description| {
                labelled_text(
                    "content-unavailable-description",
                    description,
                    GpuiThemeTextStyle::BODY
                        .styled_div(true)
                        .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY)),
                    cx,
                )
            }))
            .when(has_actions, |pane| {
                pane.child(
                    Self::actions_row()
                        .when(has_description, |row| {
                            row.mt(ThemeSpace::GROUP)
                                .pl(ThemeSpace::FIELD_INSET + ThemeSpace::HAIRLINE)
                        })
                        .children(self.actions),
                )
            })
    }
}
