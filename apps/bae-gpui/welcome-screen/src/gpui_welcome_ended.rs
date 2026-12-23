use bae_gpui_bae_kit::{strings::Strings, text, theme::GpuiTheme};
use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, GpuiButton, WindowAction,
};
use bae_gpui_components::{GpuiStep, GpuiStepActions};
use gpui::{App, Entity, IntoElement, RenderOnce, SharedString, Window};

use crate::failure_notice::focus_of;

/// A join or pairing that ended without letting this device in: one step that says so and what
/// to do, with OK.
#[derive(IntoElement)]
pub(crate) struct GpuiWelcomeEnded {
    pub title: SharedString,
    pub text: SharedString,
    pub ok: WindowAction,
    pub theme: GpuiTheme,
    pub strings: Entity<Strings>,
}

impl RenderOnce for GpuiWelcomeEnded {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = self.theme;
        let label = text!(self.strings.read(cx), Localizable, "OK").into_owned();
        let focus = focus_of("welcome-ended-ok", window, cx);
        let ok = self.ok;
        let actions = GpuiStepActions::element([GpuiButton {
            kind: ButtonKind::Primary,
            ..Default::default()
        }
        .element(
            Control::new("welcome-ended-ok", label, &focus),
            theme,
            ButtonAction::Default,
            move |window, cx| ok(window, cx),
            cx,
        )]);
        GpuiStep { title: self.title, text: Some(self.text), theme }.element(
            "welcome-ended-title",
            [actions.into_any_element()],
        )
    }
}
