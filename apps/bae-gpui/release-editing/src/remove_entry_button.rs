//! ⊗, which removes one entry of a list, named for the entry.

use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, text, theme::GpuiTheme};
use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton,
};
use gpui::{App, ElementId, IntoElement, RenderOnce, Window};

use crate::fact_button::Press;

#[derive(IntoElement)]
pub(crate) struct GpuiRemoveEntryButton {
    pub id: ElementId,
    /// The entry it removes.
    pub what: String,
    pub enabled: bool,
    pub remove: Press,
    pub strings: Rc<Strings>,
    pub theme: GpuiTheme,
}

impl RenderOnce for GpuiRemoveEntryButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus =
            window.use_keyed_state((self.id.clone(), "focus"), cx, |_, cx| cx.focus_handle());
        let label = text!(&self.strings, Localizable, "Remove %@", self.what);
        let control =
            Control::new(self.id, label.into_owned(), focus.read(cx)).enabled(self.enabled);
        let remove = self.remove;
        GpuiButton {
            kind: ButtonKind::Icon("cancel.svg"),
            size: ButtonSize::Small,
            tone: ButtonTone::Destructive,
            ..Default::default()
        }
        .element(
            control,
            self.theme,
            ButtonAction::Press,
            move |window, cx| remove(window, cx),
            cx,
        )
    }
}
