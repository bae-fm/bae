//! The library that the library's boards draw: the grid's albums, the lists of the other
//! views and the open albums, over the main window's library.

pub mod people;
pub mod work;

use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeAlbum, BridgeAlbumAppearance, BridgeAlbumsList, BridgeAlbumsListRows,
    BridgeArtistSummary, BridgeComposerSummary, BridgeCountLabel, BridgeError, BridgeErrorCategory,
    BridgeLibraryBrowseSection, BridgePlaybackValueState, BridgeRecordedStorage,
    BridgeReleaseChoice, BridgeReleaseName, BridgeSyncTone,
};
use bae_gpui_fake_core::{
    sync_shown, with_storage, FakeAlbumBrowse, FakeBridgeHost, FakeLibrary, OwedAnswers,
};

use crate::{
    album, board_picture_bytes,
    main_window::{self, answer_library_picture, cover, credit},
    settings::sync_page,
};

/// The albums that a grid scrolled by a row shows past the boards' eight.
const LATER: [(&str, &str, i32); 4] = [
    ("Late Arrivals", "The Cold Assassins", 1974),
    ("Northbound", "Mara Quill", 1974),
    ("Blue Room Sessions", "Ines Varga Trio", 1959),
    ("Harbor Bells", "Odile Fen", 1969),
];

/// What the library's lists answer.
#[derive(Default)]
pub struct Listing {
    pub albums: Vec<BridgeAlbumAppearance>,
    pub sections: Vec<BridgeLibraryBrowseSection>,
    pub artists: Vec<BridgeArtistSummary>,
    pub composers: Vec<BridgeComposerSummary>,
}

impl Listing {
    /// The fake lists that answer this.
    pub(crate) fn browse(self) -> FakeAlbumBrowse {
        let Listing { albums, sections, artists, composers } = self;
        let listed = move |list| match list {
            BridgeAlbumsList::AlbumGrid { .. } => {
                BridgeAlbumsListRows::Albums { rows: albums.clone() }
            }
            BridgeAlbumsList::Artists { .. } => {
                BridgeAlbumsListRows::Artists { rows: artists.clone() }
            }
            BridgeAlbumsList::Composers { .. } => {
                BridgeAlbumsListRows::Composers { rows: composers.clone() }
            }
        };
        FakeAlbumBrowse::new(OwedAnswers::default(), listed, sections)
    }
}

/// The main window's library, playing, whose lists answer `listing`, with the pictures of
/// what they list.
pub fn listing(listing: Listing) -> FakeLibrary {
    let mut library = main_window::library();
    let pictures = listing
        .albums
        .iter()
        .filter_map(|row| row.album.cover.as_ref())
        .chain(listing.sections.iter().filter_map(|section| section.image.as_ref()))
        .chain(listing.artists.iter().filter_map(|artist| artist.image.as_ref()))
        .chain(listing.composers.iter().filter_map(|composer| composer.image.as_ref()));
    for image in pictures {
        let bytes = board_picture_bytes(&image.id);
        answer_library_picture(&library, image, bytes);
    }
    library.browse = listing.browse();
    library
}

/// An album after the main window's four.
fn album(title: &str, artist: &str, year: i32) -> BridgeAlbum {
    BridgeAlbum {
        id: format!("album-{title}"),
        title: title.into(),
        year: Some(year),
        is_compilation: false,
        artist_line: credit(artist),
        primary_release_id: format!("release-{title}"),
        cover: Some(cover(title)),
    }
}

fn appearance(album: BridgeAlbum) -> BridgeAlbumAppearance {
    BridgeAlbumAppearance {
        display_artist_line: Some(album.artist_line.clone()),
        primary_release_unplayable: false,
        album,
    }
}

/// The first four albums of the boards' grid, as the main window's library lists them.
pub fn first_albums() -> Vec<BridgeAlbumAppearance> {
    main_window::GRID.map(|album| appearance(main_window::grid_album(album))).into()
}

/// The boards' eight albums.
pub fn albums() -> Vec<BridgeAlbumAppearance> {
    let more = main_window::MORE.map(|album| appearance(main_window::grid_album(album)));
    first_albums().into_iter().chain(more).collect()
}

/// The boards' albums with those a scrolled grid shows after them.
pub fn scrolled_albums() -> Vec<BridgeAlbumAppearance> {
    let later = LATER.map(|(title, artist, year)| appearance(album(title, artist, year)));
    albums().into_iter().chain(later).collect()
}

/// `albums` grouped by artist, as `sections` lists them: each artist's name and how many of
/// the albums are theirs. A card under its artist's heading names no artist.
fn by_artist(albums: &[(&str, &str, i32)], sections: &[(&str, u64)]) -> Listing {
    let albums = albums
        .iter()
        .map(|&(title, artist, year)| BridgeAlbumAppearance {
            display_artist_line: None,
            ..appearance(album(title, artist, year))
        })
        .collect();
    let mut first_position = 0;
    let sections = sections
        .iter()
        .map(|&(artist, album_count)| {
            let section = BridgeLibraryBrowseSection {
                id: artist.into(),
                title: artist.into(),
                image: Some(cover(artist)),
                first_position,
                album_count,
                artist_lines: vec![false; album_count as usize],
            };
            first_position += album_count;
            section
        })
        .collect();
    Listing { albums, sections, ..Listing::default() }
}

/// The albums of the grid grouped by artist, with their sections.
pub fn grouped() -> Listing {
    by_artist(
        &[
            ("Paper Lanterns", "The Cold Assassins", 1971),
            ("Long Weekend", "The Cold Assassins", 1976),
            ("Late Arrivals", "The Cold Assassins", 1974),
            ("Small Hours", "Tomas Brell", 1965),
        ],
        &[("The Cold Assassins", 3), ("Tomas Brell", 1)],
    )
}

/// The grouped grid with enough albums to scroll the first artist's heading out of it.
pub fn grouped_long() -> Listing {
    by_artist(
        &[
            ("Low Tide Hours", "Mara Quill", 1992),
            ("Field Recordings", "Mara Quill", 1979),
            ("Northbound", "Mara Quill", 1974),
            ("Driftwood", "Mara Quill", 1972),
            ("Copper Sky", "Odile Fen", 1972),
            ("Winter Kitchen", "Odile Fen", 1971),
            ("Small Hours", "Tomas Brell", 1965),
        ],
        &[("Mara Quill", 4), ("Odile Fen", 2), ("Tomas Brell", 1)],
    )
}

/// The composers that the Composers view lists, each of one work.
pub fn composers() -> Vec<BridgeComposerSummary> {
    ["Ada Lindqvist", "Ines Varga", "Mara Quill", "Odile Fen", "Pell Marsh", "Tomas Brell"]
        .map(|name| BridgeComposerSummary {
            person_id: name.into(),
            name: name.into(),
            count_line: BridgeCountLabel { key: "core.library.work_count".into(), count: 1 },
            image: Some(cover(name)),
        })
        .into()
}

/// `library` with nothing playing on this device.
pub fn idle(mut library: FakeLibrary) -> FakeLibrary {
    library.playback = BridgePlaybackValueState::Stopped;
    library.buffered = Vec::new();
    library
}

/// `library` on a cloud home in Dropbox, with its changes all sent.
pub fn on_dropbox(mut library: FakeLibrary) -> FakeLibrary {
    let location = Some(sync_page::dropbox_location());
    library.seed = Ok(with_storage(BridgeRecordedStorage { location, access: None }));
    library.sync_shown = sync_shown("core.sync.synced", BridgeSyncTone::Success);
    library
}

/// Fails the reads of `library`'s lists, as a busy database does.
pub fn unreadable(library: FakeLibrary) -> FakeLibrary {
    let error = BridgeError::diagnostic(
        BridgeErrorCategory::DatabaseBusy,
        "SqliteFailure(DatabaseBusy)\ndatabase is locked",
    );
    library.browse.listing.fail_lists(Some(error));
    library
}

/// The library with the open album on the CD, whose audio is on another device, and on a
/// reissue.
pub fn two_releases() -> FakeBridgeHost {
    let mut library = listing(Listing { albums: first_albums(), ..Listing::default() });
    let mut page = album::page();
    album::storage::keep_elsewhere(&mut page);
    page.choices.releases.push(BridgeReleaseChoice {
        id: "release-reissue".into(),
        name: BridgeReleaseName::Named { name: "LP · 2014 reissue".into() },
        holds_current_track: false,
    });
    page.choices.shows_release_choices = true;
    library.albums.page = Some(Arc::new(page));
    FakeBridgeHost::with_library(library)
}
