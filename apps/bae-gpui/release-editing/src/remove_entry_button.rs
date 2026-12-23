//! ⊗, which removes one entry of a list, named for the entry.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeIcon},
};
use bae_gpui_bae_kit_views::{
    control::{kept_focus, Control},
    ButtonAction, WindowAction,
};
use bae_gpui_components::{GpuiIconButton, IconButtonLook};
use gpui::{App, ElementId, IntoElement, RenderOnce, Window};

#[derive(IntoElement)]
pub(crate) struct GpuiRemoveEntryButton {
    pub id: ElementId,
    /// The entry it removes.
    pub what: String,
    pub enabled: bool,
    pub remove: WindowAction,
    pub strings: Rc<Strings>,
    pub theme: GpuiTheme,
}

impl RenderOnce for GpuiRemoveEntryButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = kept_focus(self.id.clone(), window, cx);
        let label = text!(&self.strings, Localizable, "Remove %@", self.what);
        let control = Control::new(self.id, label.into_owned(), &focus).enabled(self.enabled);
        let remove = self.remove;
        GpuiIconButton {
            control,
            icon: "cancel.svg",
            icon_size: GpuiThemeIcon::MEDIUM,
            help: None,
            value: None,
            look: IconButtonLook::RemoveEntry,
            theme: self.theme,
        }
        .element(ButtonAction::Press, move |window, cx| remove(window, cx), cx)
    }
}
