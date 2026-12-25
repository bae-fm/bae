//! One catalog that a typed search still waits on.

use bae_gpui_bae_kit::{
    bridge_words::StatusTone,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::{help_tip, Control, OnReturn},
    shot_elements::shown_text,
    GpuiSpinner, StatusGlyph,
};
use gpui::{
    div, px, AnyElement, App, ElementId, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Role, SharedString, StatefulInteractiveElement, Styled, Window,
};

pub enum SearchSourceStatus<'a> {
    Searching,
    /// The catalog did not answer; `reason` shows on hover.
    Failed {
        reason: SharedString,
        retry_focus: &'a FocusHandle,
    },
}

/// A catalog under the results, set in from their edge: a spinner while it searches, a warning
/// with its Retry once it failed.
pub struct GpuiSearchSourceLine<'a> {
    pub id: ElementId,
    pub catalog: SharedString,
    pub status: SearchSourceStatus<'a>,
}

impl GpuiSearchSourceLine<'_> {
    pub fn element(
        self,
        theme: GpuiTheme,
        strings: &Strings,
        retry: impl Fn(&mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let direction = TextDirection::translated(strings);
        let detail = |words: SharedString| {
            GpuiThemeTextStyle::DETAIL
                .styled_div(true)
                .text_color(theme.color(GpuiThemeColor::TEXT_TERTIARY))
                .child(shown_text(words, cx))
        };
        let line = direction.row(div()).items_center().gap(ThemeSpace::COMPACT);
        let line = direction.pad(line, ThemeSpace::GROUP, px(0.));
        match self.status {
            SearchSourceStatus::Searching => {
                let words = text!(strings, Localizable, "Searching %@…", self.catalog.as_ref());
                line.child(GpuiSpinner::unnamed(strings, theme).sized(px(11.)))
                    .child(detail(words.into_owned().into()))
                    .into_any_element()
            }
            SearchSourceStatus::Failed { reason, retry_focus } => {
                let failed = StatusGlyph {
                    tone: StatusTone::Warning,
                    icon: GpuiThemeIcon {
                        size: GpuiThemeTextStyle::DETAIL.size,
                        weight: GpuiThemeTextStyle::DETAIL.weight,
                    },
                    muted: false,
                }
                .element(
                    Some(text!(strings, Localizable, "Failed").into_owned().into()),
                    theme,
                    cx,
                );
                let label = text!(strings, Localizable, "Retry").into_owned();
                let control = Control::new(self.id.clone(), label, retry_focus);
                let word = control.element(
                    GpuiThemeTextStyle::DETAIL
                        .styled_div(true)
                        .text_color(theme.accent())
                        .child(shown_text(control.label.clone(), cx)),
                    Role::Button,
                    theme,
                );
                let retry = control.pressed_button(word, OnReturn::PassOn, retry, cx);
                line.children(failed)
                    .child(
                        detail(self.catalog.clone())
                            .id((self.id, "catalog"))
                            .role(Role::Label)
                            .aria_value(self.catalog)
                            .aria_description(reason.clone())
                            .tooltip(help_tip(reason, theme)),
                    )
                    .child(retry)
                    .into_any_element()
            }
        }
    }
}
