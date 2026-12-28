//! The button that opens the typed search.

use bae_gpui_bae_kit::{strings::Strings, text, theme::GpuiTheme};
use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton,
};
use gpui::{AnyElement, App, FocusHandle, Window};

/// Opens the search with the cursor in its first field, for a section with nothing to pick
/// from.
pub struct SearchManuallyButton<'a> {
    pub focus: &'a FocusHandle,
}

impl SearchManuallyButton<'_> {
    pub fn element(
        self,
        theme: GpuiTheme,
        strings: &Strings,
        press: impl Fn(&mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let label = text!(strings, Localizable, "Search manually");
        GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited).element(
            Control::new("search-manually", label, self.focus),
            theme,
            ButtonAction::Press,
            press,
            cx,
        )
    }
}
