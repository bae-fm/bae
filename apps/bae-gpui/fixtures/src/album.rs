//! The page of the album that the album boards open over the main window's library.

use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeAlbumHead, BridgeAlbumRating, BridgeCurrentTrackState, BridgeDurationClock,
    BridgePersonLink, BridgeReleaseName, BridgeStars, BridgeTrack, BridgeTrackGroup,
    BridgeTrackRating,
};
use bae_gpui_bae_kit_store::AlbumDetail;
use bae_gpui_fake_core::{fake_album_page, FakeBridgeHost};

use crate::{
    main_window::{self, ALBUM, ALBUM_ID, PLAYING_TRACK_ID, RELEASE_ID},
    playlists,
};

/// The titles and lengths in seconds of [`ALBUM`]'s tracks.
const TRACKS: [(&str, u64); 10] = [
    ("Harbor Lights", 272),
    ("The Long Way Home", 312),
    ("Second Floor", 225),
    ("Low Tide Hours", 303),
    ("Tin Roof", 341),
    ("Margins", 295),
    ("Weather Report Card", 276),
    ("Old Dog", 177),
    ("Night Ferry", 276),
    ("Slow Morning", 622),
];

/// The main window's library with the page of its open album.
pub fn library() -> FakeBridgeHost {
    let mut library = main_window::library();
    library.albums.page = Some(Arc::new(page(|_| BridgeTrackRating::Hidden)));
    FakeBridgeHost::with_library(library)
}

/// The main window's library with the person's playlists and the page of its open album, whose
/// tracks the person rates by stars.
pub fn rated_library() -> FakeBridgeHost {
    let mut library = main_window::library();
    playlists::give(&mut library);
    library.albums.page = Some(Arc::new(page(|number| {
        let mine = match number {
            1 => Some(BridgeStars::Five),
            4 => Some(BridgeStars::Four),
            7 => Some(BridgeStars::Three),
            _ => None,
        };
        BridgeTrackRating::Stars { mine }
    })));
    FakeBridgeHost::with_library(library)
}

/// The album's page, each track rated as `rating` says of its number.
fn page(rating: impl Fn(u32) -> BridgeTrackRating) -> AlbumDetail {
    let mut album = main_window::grid_album(ALBUM);
    let artist = &mut album.artist_line.names[0];
    artist.link = Some(BridgePersonLink::Artist { id: "artist-mara-quill".into() });
    let cover = album.cover.clone();
    let name = BridgeReleaseName::Named { name: "CD".into() };
    let tracks = TRACKS.iter().zip(1u32..).map(|(&(title, seconds), number)| {
        let id = format!("track-{number}");
        let current = (id == PLAYING_TRACK_ID).then_some(BridgeCurrentTrackState::Playing);
        BridgeTrack {
            id,
            title: title.into(),
            duration_clock: BridgeDurationClock::of_length(seconds * 1000),
            display_artist: None,
            position_text: number.to_string(),
            rating: rating(number),
            current,
        }
    });
    let mut page = fake_album_page(ALBUM_ID, RELEASE_ID);
    page.release.name = name.clone();
    page.release.cover = cover;
    let choice = &mut page.choices.releases[0];
    choice.name = name;
    choice.holds_current_track = true;
    page.head = BridgeAlbumHead { album, rating: BridgeAlbumRating::Hidden };
    page.track_list.track_groups = vec![BridgeTrackGroup {
        heading: None,
        tracks: tracks.collect(),
        total_duration: None,
        second_column_start: Some(5),
    }];
    page
}
