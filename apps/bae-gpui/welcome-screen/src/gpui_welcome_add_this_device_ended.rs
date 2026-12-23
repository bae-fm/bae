use bae_gpui_bae_kit::{strings::Strings, text, theme::GpuiTheme};
use bae_gpui_bae_kit_views::{
    control::Control, focus::kept_focus, ButtonAction, ButtonKind, GpuiButton, WindowAction,
};
use bae_gpui_components::{GpuiStep, GpuiStepActions};
use gpui::{App, Entity, IntoElement, RenderOnce, SharedString, Window};

/// A pairing code that ended without letting this device in: one step that says where to get a
/// new one, with OK.
#[derive(IntoElement)]
pub(crate) struct GpuiWelcomeAddThisDeviceEnded {
    pub ok: WindowAction,
    pub theme: GpuiTheme,
    pub strings: Entity<Strings>,
}

impl RenderOnce for GpuiWelcomeAddThisDeviceEnded {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = self.theme;
        let strings = self.strings.read(cx);
        let title = text!(strings, Localizable, "This code has ended").into_owned();
        let text =
            text!(strings, Localizable, "Open Add device on your other device for a new one.")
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
