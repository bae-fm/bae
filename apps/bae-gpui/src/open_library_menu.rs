//! The libraries that *File ▸ Open Library* lists.

use bae_gpui_bae_kit::{BridgeLibrary, BridgeLibraryNeighbors};
use bae_gpui_bae_kit_services::{LibraryListing, WelcomeListings};
use gpui::{App, Entity};

/// The libraries of this computer's listing, which a menu lists as it opens and keeps in that order
/// while it is open.
pub(crate) struct OpenLibraryMenu {
    listing: Entity<WelcomeListings>,
}

impl OpenLibraryMenu {
    pub(crate) fn new(listing: Entity<WelcomeListings>) -> Self {
        Self { listing }
    }

    /// What the last read of the listing answered.
    pub(crate) fn listing<'a>(&self, cx: &'a App) -> &'a LibraryListing {
        self.listing.read(cx).state()
    }

    /// The listed libraries, which the keys go by: none until the listing has been read.
    pub(crate) fn libraries<'a>(&self, cx: &'a App) -> &'a [BridgeLibrary] {
        match self.listing(cx) {
            LibraryListing::Listed(listing) => &listing.libraries,
            LibraryListing::Loading | LibraryListing::Failed(_) => &[],
        }
    }

    pub(crate) fn lists(&self, id: &str, cx: &App) -> bool {
        self.libraries(cx).iter().any(|library| library.id == id)
    }

    /// The libraries that *Next Library* and *Previous Library* open.
    pub(crate) fn neighbors<'a>(&self, cx: &'a App) -> Option<&'a BridgeLibraryNeighbors> {
        match self.listing(cx) {
            LibraryListing::Listed(listing) => listing.active_neighbors.as_ref(),
            LibraryListing::Loading | LibraryListing::Failed(_) => None,
        }
    }
}
