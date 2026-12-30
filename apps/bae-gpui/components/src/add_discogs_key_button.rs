use bae_gpui_bae_kit::{
    bridge_catalog_name, strings::Strings, text, theme::GpuiTheme, BridgeCatalog,
};
use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton,
};
use gpui::{AnyElement, App, FocusHandle, Window};

/// The button that opens the settings where the person enters a Discogs key.
pub struct AddDiscogsKeyButton<'a> {
    pub focus: &'a FocusHandle,
}

impl AddDiscogsKeyButton<'_> {
    /// The button while Discogs wants a key, and nothing once it doesn't.
    pub fn element(
        self,
        discogs_key_needed: bool,
        theme: GpuiTheme,
        strings: &Strings,
        open_key_settings: impl Fn(&mut Window, &mut App) + 'static,
        cx: &App,
    ) -> Option<AnyElement> {
        discogs_key_needed.then(|| {
            let catalog = bridge_catalog_name(BridgeCatalog::Discogs);
            let label = text!(strings, Localizable, "Add %@ key…", catalog);
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("add-discogs-key", label, self.focus),
                    theme,
                    ButtonAction::Press,
                    open_key_settings,
                    cx,
                )
        })
    }
}
