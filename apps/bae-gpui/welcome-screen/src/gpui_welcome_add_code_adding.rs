use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, ThemeSpace},
};
use bae_gpui_bae_kit_views::{control::Control, ButtonAction, GpuiButton, WindowAction};
use bae_gpui_components::GpuiProgressContainer;
use gpui::{div, px, App, Entity, IntoElement, ParentElement, Pixels, RenderOnce, Styled, Window};

use crate::failure_notice::focus_of;

const PROGRESS_WIDTH: Pixels = px(360.);

/// A restore running, or a pairing before its request is sent: the step it is on over a bar of
/// how much of it is done, with Cancel.
#[derive(IntoElement)]
pub(crate) struct GpuiWelcomeAddCodeAdding {
    pub progress: Option<Entity<GpuiProgressContainer>>,
    pub cancel: WindowAction,
    pub theme: GpuiTheme,
    pub strings: Entity<Strings>,
}

impl RenderOnce for GpuiWelcomeAddCodeAdding {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let label = text!(self.strings.read(cx), Localizable, "Cancel").into_owned();
        let focus = focus_of("welcome-setup-cancel", window, cx);
        let cancel = self.cancel;
        let cancel = GpuiButton::default().element(
            Control::new("welcome-setup-cancel", label, &focus),
            self.theme,
            ButtonAction::Press,
            move |window, cx| cancel(window, cx),
            cx,
        );
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(ThemeSpace::SECTION)
            .children(self.progress.map(|progress| div().w(PROGRESS_WIDTH).child(progress)))
            .child(cancel)
    }
}
