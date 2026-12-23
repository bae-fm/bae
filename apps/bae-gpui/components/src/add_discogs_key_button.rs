use bae_gpui_bae_kit::{
    bridge_catalog_name, strings::Strings, text, theme::GpuiTheme, BridgeCatalog, BridgeConfig,
};
use bae_gpui_bae_kit_views::{control::Control, ButtonAction, GpuiButton};
use gpui::{AnyElement, App, FocusHandle, Window};

/// The button that opens the settings where the person enters a Discogs key.
pub struct AddDiscogsKeyButton<'a> {
    pub focus: &'a FocusHandle,
}

impl AddDiscogsKeyButton<'_> {
    /// The button while Discogs can't be asked, and nothing once it can.
    pub fn element(
        self,
        config: &BridgeConfig,
        theme: GpuiTheme,
        strings: &Strings,
        open_key_settings: impl Fn(&mut Window, &mut App) + 'static,
        cx: &App,
    ) -> Option<AnyElement> {
        (!config.discogs_usable).then(|| {
            let catalog = bridge_catalog_name(BridgeCatalog::Discogs);
            let label = text!(strings, Localizable, "Add %@ key…", catalog);
            GpuiButton::default().element(
                Control::new("add-discogs-key", label, self.focus),
                theme,
                ButtonAction::Press,
                open_key_settings,
                cx,
            )
        })
    }
}
