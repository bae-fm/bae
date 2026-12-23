//! One file of a release on one line: its name in mono, why it is damaged after the name in the
//! warning color, and its size at the far side.

use bae_gpui_bae_kit::{
    bridge_words::StatusTone,
    strings::Strings,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::shot_text, StatusGlyph, WindowAction,
};
use bae_gpui_components::LineCut;
use gpui::{
    div, prelude::FluentBuilder, App, ElementId, Entity, IntoElement, ParentElement, RenderOnce,
    Role, SharedString, Styled, Window,
};

use crate::source_audition_button::{SourceAudition, SourceAuditionButton};

/// What a person can do with a file's row.
pub enum ReleaseFileAction {
    /// The whole row is one button, which opens the document.
    Open(WindowAction),
    /// A Play or Stop button before the size plays the audio.
    Audition(SourceAudition),
}

#[derive(IntoElement)]
pub struct GpuiReleaseFileRow {
    pub id: ElementId,
    pub name: SharedString,
    pub size: SharedString,
    /// Why the file is damaged, when it is.
    pub damage: Option<SharedString>,
    pub action: Option<ReleaseFileAction>,
    pub strings: Entity<Strings>,
    pub theme: GpuiTheme,
}

impl RenderOnce for GpuiReleaseFileRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = self.theme;
        let direction =
            bae_gpui_bae_kit::text_direction::TextDirection::translated(self.strings.read(cx));
        let (open, audition) = match self.action {
            Some(ReleaseFileAction::Open(open)) => (Some(open), None),
            Some(ReleaseFileAction::Audition(audition)) => (None, Some(audition)),
            None => (None, None),
        };
        let name = GpuiThemeTextStyle::MONO
            .styled_div(true)
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_overflow(LineCut::FileName.overflow())
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(shot_text(self.name.clone(), cx));
        let damage = self.damage.map(|damage| {
            let glyph = StatusGlyph {
                tone: StatusTone::Warning,
                icon: GpuiThemeIcon::SMALL,
                muted: false,
                label: None,
            };
            direction
                .row(GpuiThemeTextStyle::DETAIL.styled_div(true))
                .flex_none()
                .items_center()
                .gap(ThemeSpace::INLINE)
                .text_color(theme.color(GpuiThemeColor::WARNING))
                .children(glyph.element(theme, cx))
                .child(shot_text(damage, cx))
        });
        let audition = audition.map(|audition| SourceAuditionButton {
            id: ElementId::from((self.id.clone(), "audition")),
            audition,
            strings: self.strings.clone(),
            theme,
        });
        let size = GpuiThemeTextStyle::CELL
            .styled_div(true)
            .flex_none()
            .text_color(theme.color(GpuiThemeColor::TEXT_TERTIARY))
            .child(shot_text(self.size, cx));
        let trailing = direction
            .row(div())
            .flex_none()
            .items_center()
            .gap(ThemeSpace::GROUP)
            .map(|view| if direction.is_rtl() { view.mr_auto() } else { view.ml_auto() })
            .children(audition)
            .child(size);
        let content = direction
            .row(div())
            .w_full()
            .items_center()
            .gap(ThemeSpace::GROUP)
            .px(ThemeSpace::LINE)
            .py(ThemeSpace::RELATED)
            .child(name)
            .children(damage)
            .child(trailing);
        match open {
            None => content.into_any_element(),
            Some(open) => {
                let focus = window.use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle());
                let control = Control::new(self.id, self.name, focus.read(cx));
                let view = control.element(content, Role::Button, theme);
                control.pressed_button(view, false, move |window, cx| open(window, cx), cx)
            }
        }
    }
}
