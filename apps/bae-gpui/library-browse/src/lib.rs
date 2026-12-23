//! The artists and composers lists, and the person and work pages.

mod artist_album_grid;
mod artist_album_tile;
mod browse_list;
mod browse_split;
mod library_page;
mod library_people;

pub use artist_album_grid::GpuiArtistAlbumGrid;
pub use artist_album_tile::GpuiArtistAlbumTile;
pub use library_page::{GpuiLibraryPage, LibraryPagePlace};
pub use library_people::{
    BrowseSummaryDisplay, GpuiLibraryArtists, GpuiLibraryComposers, GpuiLibraryPeople,
    LibraryPeopleHost, LibraryPeopleLook, LibraryPeopleStores,
};
