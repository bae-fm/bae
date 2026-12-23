use bae_gpui_bae_kit::{strings::Strings, text, theme::GpuiTheme};
use bae_gpui_bae_kit_views::WindowAction;
use gpui::{App, Entity, IntoElement, RenderOnce, Window};

use crate::ended_step::ended_step;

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
        let strings = self.strings.read(cx);
        let title = text!(strings, Localizable, "This invite has ended").into_owned();
        let text = text!(strings, Localizable, "Ask %@ for a new one.", self.inviter.as_str())
            .into_owned();
        ended_step(title, text, self.ok, self.theme, &self.strings, window, cx)
    }
}
