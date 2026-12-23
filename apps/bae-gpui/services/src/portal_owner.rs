//! The window that owns a desktop portal's dialog.

use ashpd::WindowIdentifier;
use gpui::Window;
use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle};

/// A window's handles, read while the window can be borrowed.
pub(crate) struct PortalOwner(Option<(RawWindowHandle, RawDisplayHandle)>);

pub(crate) fn portal_owner(window: &Window) -> PortalOwner {
    // Without its handles the window cannot own the dialog, which the portal allows.
    match (HasWindowHandle::window_handle(window), window.display_handle()) {
        (Ok(window), Ok(display)) => PortalOwner(Some((window.as_raw(), display.as_raw()))),
        (Err(error), _) | (_, Err(error)) => {
            tracing::warn!("A portal dialog opens with no owner window: {error}");
            PortalOwner(None)
        }
    }
}

impl PortalOwner {
    /// What a portal request names its owner by. A compositor that cannot export the window
    /// gives none.
    pub(crate) async fn identifier(self) -> Option<WindowIdentifier> {
        let (window, display) = self.0?;
        WindowIdentifier::from_raw_handle(&window, Some(&display)).await
    }
}
