//! The Play button of a source in an import, and the Stop button that replaces it while the
//! second player plays that source.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, ThemeOpacity},
    BridgeFileAudition, BridgePreviewTarget,
};
use bae_gpui_bae_kit_views::{
    control::{help_tip, symbol, Control, OnReturn},
    focus::kept_focus,
    WindowAction,
};
use gpui::{
    div, prelude::FluentBuilder, App, ElementId, Entity, IntoElement, ParentElement, RenderOnce,
    Role, StatefulInteractiveElement, Styled, Window,
};

/// What the second player's button for one source does.
#[derive(Clone)]
pub struct SourceAudition {
    /// Whether the player plays the source now, so that the button stops it.
    pub playing: bool,
    pub perform: WindowAction,
}

type Preview = Rc<dyn Fn(BridgePreviewTarget, &mut App)>;

/// The actions that play a folder's file on the second player and stop it.
#[derive(Clone)]
pub struct AuditionActions {
    /// Plays the exact source window a folder's row carries.
    pub preview: Preview,
    /// Stops whatever the second player plays.
    pub stop_preview: Rc<dyn Fn(&mut App)>,
}

impl AuditionActions {
    pub fn action(&self, audition: &BridgeFileAudition) -> SourceAudition {
        if audition.previewing {
            let stop = self.stop_preview.clone();
            return SourceAudition { playing: true, perform: Rc::new(move |_, cx| stop(cx)) };
        }
        let (preview, target) = (self.preview.clone(), audition.target.clone());
        SourceAudition {
            playing: false,
            perform: Rc::new(move |_, cx| preview(target.clone(), cx)),
        }
    }
}

#[derive(IntoElement)]
pub struct SourceAuditionButton {
    pub id: ElementId,
    pub audition: SourceAudition,
    pub strings: Entity<Strings>,
    pub theme: GpuiTheme,
    pub enabled: bool,
}

impl RenderOnce for SourceAuditionButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = kept_focus(self.id.clone(), window, cx);
        let strings = self.strings.read(cx);
        let playing = self.audition.playing;
        let label = if playing {
            text!(strings, Core, "ui.import.slots.stop")
        } else {
            text!(strings, Core, "ui.import.slots.play")
        }
        .into_owned();
        let (icon, color) = if playing {
            ("stop.svg", self.theme.accent())
        } else {
            ("play_arrow.svg", self.theme.color(GpuiThemeColor::TEXT_SECONDARY))
        };
        let enabled = self.enabled;
        let control = Control::new(self.id, label.clone(), &focus).enabled(enabled);
        let face =
            div().flex().flex_none().child(symbol(icon, GpuiThemeIcon::CHIP.symbol_size(), color));
        let view = control
            .element(face, Role::Button, self.theme)
            .when(!enabled, |view| view.opacity(ThemeOpacity::OFF))
            .tooltip(help_tip(label.into(), self.theme));
        let perform = self.audition.perform;
        control.pressed_button(view, OnReturn::PassOn, move |window, cx| perform(window, cx), cx)
    }
}
