use bae_gpui_bae_kit::{strings::Strings, text, theme::GpuiTheme};
use bae_gpui_bae_kit_views::WindowAction;
use gpui::{App, Entity, IntoElement, RenderOnce, Window};

use crate::ended_step::ended_step;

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
        let strings = self.strings.read(cx);
        let title = text!(strings, Localizable, "This code has ended").into_owned();
        let text =
            text!(strings, Localizable, "Open Add device on your other device for a new one.")
                .into_owned();
        ended_step(title, text, self.ok, self.theme, &self.strings, window, cx)
    }
}
