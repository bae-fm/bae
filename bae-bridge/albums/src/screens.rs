//! The subscriptions to album pages, release details and browse lists.

use bae_store::live_query::LiveValues;

mod browse;
mod detail;
#[cfg(desktop)]
mod files;
mod lists;
mod release_gallery;

pub use browse::*;
pub use detail::*;
#[cfg(desktop)]
pub use files::*;
pub use lists::*;
pub use release_gallery::*;

pulled_read! {
    /// The artist sections of the album grid grouped by artist: each artist's
    /// heading and where its albums start in the grid's rows.
    AlbumSectionsSubscription:
        LiveValues<Vec<crate::types::BridgeLibraryBrowseSection>> => Vec<crate::types::BridgeLibraryBrowseSection>,
    converted by std::convert::identity,
    built by album_sections
}

pulled_read! {
    /// Where an album's card is in the album grid, or none once the grid
    /// shows no such card.
    AlbumPlaceSubscription:
        LiveValues<Option<crate::types::BridgeAlbumPlace>> => Option<crate::types::BridgeAlbumPlace>,
    converted by std::convert::identity,
    built by album_place
}
