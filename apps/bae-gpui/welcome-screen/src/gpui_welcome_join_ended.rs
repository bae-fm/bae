use bae_gpui_bae_kit::{strings::Strings, text, theme::GpuiTheme};
use bae_gpui_bae_kit_views::{
    control::Control, focus::kept_focus, ButtonAction, ButtonKind, GpuiButton, WindowAction,
};
use bae_gpui_components::{GpuiStep, GpuiStepActions};
use gpui::{App, Entity, IntoElement, RenderOnce, SharedString, Window};

/// An invite that ended without letting this device in: one step that says to ask its sender
/// for a new one, with OK.
#[derive(IntoElement)]
pub(crate) struct GpuiWelcomeJoinEnded {
    pub inviter: String,
    pub ok: WindowAction,
    pub theme: GpuiTheme,
    pub strings: Entity<Strings>,
}

impl RenderOnce for GpuiWelcomeJoinEnded {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = self.theme;
        let strings = self.strings.read(cx);
        let title = text!(strings, Localizable, "This invite has ended").into_owned();
        let text = text!(strings, Localizable, "Ask %@ for a new one.", self.inviter.as_str())
            .into_owned();
        let label = text!(strings, Localizable, "OK").into_owned();
        let focus = kept_focus("welcome-ended-ok", window, cx);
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
        GpuiStep { title: title.into(), text: Some(SharedString::from(text)), theme }
            .element("welcome-ended-title", [actions.into_any_element()])
    }
}
