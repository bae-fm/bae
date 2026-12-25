//! One file of a release on one line: its name in mono, why it is damaged after the name in the
//! warning color, and its size at the far side.

use bae_gpui_bae_kit::{
    bridge_words::StatusTone,
    strings::Strings,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeOpacity, ThemeSpace,
    },
};
use bae_gpui_bae_kit_views::{
    control::{Control, OnReturn},
    focus::kept_focus,
    shot_elements::shot_text,
    spoken_row_name, StatusGlyph, WindowAction,
};
use bae_gpui_components::{cut_words, LineCut};
use gpui::{
    div, prelude::FluentBuilder, App, ElementId, Entity, IntoElement, ParentElement, RenderOnce,
    Role, SharedString, StatefulInteractiveElement, Styled, Window,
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
    /// Off while the release takes no change, when the row and its button take no press.
    pub enabled: bool,
}

impl RenderOnce for GpuiReleaseFileRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = self.theme;
        let enabled = self.enabled;
        let direction =
            bae_gpui_bae_kit::text_direction::TextDirection::translated(self.strings.read(cx));
        let (open, audition) = match self.action {
            Some(ReleaseFileAction::Open(open)) => (Some(open), None),
            Some(ReleaseFileAction::Audition(audition)) => (None, Some(audition)),
            None => (None, None),
        };
        let name = cut_words(
            self.name.clone(),
            LineCut::FileName,
            theme,
            GpuiThemeColor::TEXT_PRIMARY,
            cx,
        );
        // What the row shows beside its name, which the button of a row that opens leaves out.
        let beside_name =
            spoken_row_name([self.damage.as_ref(), Some(&self.size)], self.strings.read(cx));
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
            enabled,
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
                let focus = kept_focus(self.id.clone(), window, cx);
                let control = Control::new(self.id, self.name, &focus).enabled(enabled);
                let view = control
                    .element(content, Role::Button, theme)
                    .aria_description(beside_name)
                    .when(!enabled, |view| view.opacity(ThemeOpacity::OFF));
                control.pressed_button(
                    view,
                    OnReturn::PassOn,
                    move |window, cx| open(window, cx),
                    cx,
                )
            }
        }
    }
}
