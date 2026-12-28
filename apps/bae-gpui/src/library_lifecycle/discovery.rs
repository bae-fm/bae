//! Finding the library to open at launch.

use std::rc::Weak;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{BridgeErrorDetails, LibraryStateWords},
    BridgeError, BridgeLibraryListing, BridgeLibraryState,
};
use bae_gpui_bae_kit_services::LibraryBootstrapHost;
use bae_gpui_services::{desktop_services::DesktopServices, load_error::LoadError};
use gpui::{AsyncApp, Context, WeakEntity};

use super::HostServices;
use crate::{diagnostics::log_failure, RootView};

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> RootView<H> {
    /// Finds the library to open at launch, or shows why there is none to open. A removal that
    /// stopped partway shows first.
    pub(super) async fn discover(
        weak: &WeakEntity<Self>,
        services: &HostServices<H>,
        wanted: &Weak<()>,
        cx: &mut AsyncApp,
    ) -> Option<String> {
        let unfinished = services.host.clone().unfinished_removal().await;
        if wanted.strong_count() == 0 {
            return None;
        }
        let removal = match unfinished {
            Ok(removal) => removal,
            Err(error) => {
                weak.update_unless_released(cx, |root, cx| root.show_list_failure(error, cx));
                return None;
            }
        };
        if let Some(removal) = removal {
            weak.update_unless_released(cx, |root, cx| {
                root.record_unfinished_removal(removal, cx);
                root.show_home(cx);
            });
            return None;
        }
        services.library_removals.update(cx, |removals, _| removals.record_unfinished(None));
        // The launch's own read. A menu reads the list again as the window comes to the front,
        // and that ends the read the list's store has under way.
        let mut command = services.wiring.unanswered().command();
        let answer = command.run(services.host.clone().list_libraries(None)).await;
        if wanted.strong_count() == 0 {
            return None;
        }
        weak.update(cx, |root, cx| match answer {
            Err(error) if error.is_silent() => {
                tracing::debug!(
                    target: "bae_gpui",
                    "The library listing ended with no answer, so no library opens"
                );
                root.show_home(cx);
                None
            }
            answer => root.apply_listing(answer.map(|answer| answer.listing), cx),
        })
        .ok()?
    }

    /// The first library of the listing, which core puts the active one, when it can open.
    /// Otherwise shows why there is none to open.
    fn apply_listing(
        &mut self,
        listing: Result<BridgeLibraryListing, BridgeError>,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        let first = listing.map(|listing| {
            listing.has_libraries.then(|| {
                let first = listing.libraries.into_iter().next();
                first.expect("core lists a library when the device has one")
            })
        });
        match first {
            Ok(Some(library)) if library.is_openable() => return Some(library.id),
            // The welcome lists the library with why it doesn't open.
            Ok(Some(library)) => {
                if let BridgeLibraryState::Unreadable { error } = &library.state {
                    log_failure("Read the first library", error);
                }
                self.show_home(cx);
            }
            Ok(None) => self.show_home(cx),
            Err(error) => self.show_list_failure(error, cx),
        }
        None
    }

    /// Shows why this device's libraries could not be listed.
    fn show_list_failure(&mut self, error: BridgeError, cx: &mut Context<Self>) {
        log_failure("Find the device's libraries", &error);
        self.set_load_error(LoadError::list(error), cx);
        self.show_home(cx);
    }
}
