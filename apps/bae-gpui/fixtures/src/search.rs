//! What the search boards find, over the library boards' grid.

use bae_gpui_bae_kit::{
    BridgeAlbumSearchResult, BridgeArtistSummary, BridgeCanCreatePlaylist, BridgeCountLabel,
    BridgeDurationClock, BridgeImageRef, BridgeLibraryImageType, BridgeListedTrack,
    BridgeSearchResults, BridgeStars, BridgeTrackDisplay, BridgeTrackRating, BridgeTrackRow,
};
use bae_gpui_fake_core::FakeLibrary;

use crate::{
    board_picture_bytes,
    library::{albums, listing, Listing},
    main_window::{answer_library_picture, cover, credit},
};

/// The library of the search boards: the grid's albums, and a playlist a track's menu can
/// make.
pub fn library() -> FakeLibrary {
    let mut library = listing(Listing { albums: albums(), ..Listing::default() });
    library.playlists.can_create = BridgeCanCreatePlaylist { can_create: true };
    answer_library_picture(&library, &artist_picture(), board_picture_bytes("Mara Quill"));
    library
}

fn artist_picture() -> BridgeImageRef {
    BridgeImageRef {
        id: "Mara Quill".into(),
        version: "1".into(),
        image_type: BridgeLibraryImageType::Artist,
    }
}

/// What a search for "low tide" finds: an album, an artist and two tracks.
pub fn low_tide() -> BridgeSearchResults {
    let albums = vec![BridgeAlbumSearchResult {
        id: "album-low-tide-hours".into(),
        title: "Low Tide Hours".into(),
        year: Some(1992),
        artist_line: credit("Mara Quill"),
        cover: Some(cover("Low Tide Hours")),
    }];
    let artists = vec![BridgeArtistSummary {
        person_id: "artist-mara-quill".into(),
        name: "Mara Quill".into(),
        count_line: BridgeCountLabel { key: "core.library.album_count".into(), count: 4 },
        image: Some(artist_picture()),
    }];
    let tracks = vec![
        track("Harbor Lights", "Mara Quill", "Low Tide Hours", 272, Some(BridgeStars::Five)),
        track("Low Tide", "Odile Fen", "Copper Sky", 238, None),
    ];
    let mut results = BridgeSearchResults { found: true, ..BridgeSearchResults::default() };
    results.section_counts.albums = 1;
    results.section_counts.artists = 1;
    results.section_counts.tracks = 2;
    BridgeSearchResults { albums, artists, tracks, ..results }
}

pub(crate) fn track(
    title: &str,
    artist: &str,
    album: &str,
    seconds: u64,
    stars: Option<BridgeStars>,
) -> BridgeTrackRow {
    let track = BridgeListedTrack {
        track_id: format!("track-{title}"),
        display: BridgeTrackDisplay {
            title: title.into(),
            artist_line: Some(credit(artist)),
            album_id: format!("album-{album}"),
            release_id: format!("release-{album}"),
            album_title: album.into(),
            cover_image: Some(cover(album)),
        },
        duration_clock: BridgeDurationClock::of_length(seconds * 1000),
        duration_ms: seconds * 1000,
        rating: BridgeTrackRating::Stars { mine: stars },
    };
    BridgeTrackRow { track, current: None }
}
