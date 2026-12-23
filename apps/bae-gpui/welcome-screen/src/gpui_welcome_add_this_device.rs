use bae_gpui_bae_kit::{strings::Strings, text, theme::GpuiTheme};
use bae_gpui_components::{GpuiMatchCode, GpuiStep};
use gpui::{App, Entity, IntoElement, RenderOnce, Window};

/// This device waiting to be added from another of the person's devices: the number to check
/// against the one that device shows.
#[derive(IntoElement)]
pub(crate) struct GpuiWelcomeAddThisDevice {
    pub confirmation: String,
    pub theme: GpuiTheme,
    pub strings: Entity<Strings>,
}

impl RenderOnce for GpuiWelcomeAddThisDevice {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = self.theme;
        let strings = self.strings.read(cx);
        let title = text!(strings, Localizable, "Check that your other device shows this code")
            .into_owned();
        let line = text!(strings, Localizable, "Then add this device there.").into_owned();
        let waiting = text!(strings, Localizable, "Waiting for your other device…").into_owned();
        let code = GpuiMatchCode {
            code: self.confirmation.into(),
            dialog: false,
            waiting: Some(waiting.into()),
        }
        .element(theme);
        GpuiStep { title: title.into(), text: Some(line.into()), theme }
            .element("welcome-pairing-title", [code.into_any_element()])
    }
}
