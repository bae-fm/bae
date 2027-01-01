//! What the Sync page shows in place of the cloud home while another computer keeps the library.

use bae_gpui_bae_kit::{strings::Strings, text, theme::GpuiTheme, BridgeComputerRoute};
use bae_gpui_bae_kit_views::{GpuiRow, GpuiSection};
use bae_gpui_components::{BoxRow, GpuiBox};
use gpui::{App, IntoElement, Window};

/// How this computer is connected to the one that keeps the library.
pub struct GpuiKeptOn {
    /// The name of the computer that keeps it.
    pub computer: String,
    pub route: BridgeComputerRoute,
}

impl GpuiKeptOn {
    pub fn section(
        self,
        theme: GpuiTheme,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> GpuiSection {
        let connection = match self.route {
            BridgeComputerRoute::LocalNetwork => {
                text!(strings, KeptLibrary, "On your local network")
            }
            BridgeComputerRoute::Internet => text!(strings, KeptLibrary, "Over the internet"),
        };
        let mut row = GpuiRow::new(text!(strings, KeptLibrary, "Connection").into_owned());
        row.value = Some(connection.into_owned().into());
        let rows = vec![BoxRow::Row(Box::new(row))];
        let title = text!(strings, KeptLibrary, "Kept on %@", self.computer).into_owned();
        GpuiSection {
            eyebrow: None,
            title: Some(title.into()),
            content: GpuiBox { rows, empty: None }
                .element(theme, strings, window, cx)
                .into_any_element(),
            footer: None,
        }
    }
}
