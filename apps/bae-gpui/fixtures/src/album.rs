//! The page of the album that the album boards open over the main window's library.

use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeAlbumHead, BridgeAlbumRating, BridgeAlbumReleaseChoices, BridgeAlbumTrackList,
    BridgeCurrentTrackState, BridgeDurationClock, BridgePersonLink, BridgeRelease,
    BridgeReleaseChoice, BridgeReleaseName, BridgeReleasePlayability, BridgeTrack,
    BridgeTrackGroup, BridgeTrackRating,
};
use bae_gpui_bae_kit_store::AlbumDetail;
use bae_gpui_fake_core::FakeBridgeHost;

use crate::main_window::{self, ALBUM, ALBUM_ID, PLAYING_TRACK_ID, RELEASE_ID};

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
    library.albums.pages = Arc::new(vec![page()]);
    FakeBridgeHost::with_library(library)
}

fn page() -> AlbumDetail {
    let mut album = main_window::grid_album(ALBUM);
    let artist = &mut album.artist_line.names[0];
    artist.link = Some(BridgePersonLink::Artist { id: "artist-mara-quill".into() });
    let cover = album.cover.clone();
    let name = BridgeReleaseName::Named { name: "CD".into() };
    let tracks = TRACKS.iter().zip(1..).map(|(&(title, seconds), number)| {
        let id = format!("track-{number}");
        let current = (id == PLAYING_TRACK_ID).then_some(BridgeCurrentTrackState::Playing);
        BridgeTrack {
            id,
            title: title.into(),
            duration_clock: BridgeDurationClock::of_length(seconds * 1000),
            display_artist: None,
            position_text: number.to_string(),
            rating: BridgeTrackRating::Hidden,
            current,
        }
    });
    AlbumDetail {
        head: BridgeAlbumHead { album, rating: BridgeAlbumRating::Hidden },
        choices: BridgeAlbumReleaseChoices {
            releases: vec![BridgeReleaseChoice {
                id: RELEASE_ID.into(),
                name: name.clone(),
                holds_current_track: true,
            }],
            shown_release_index: 0,
            shown_release_can_become_primary: false,
            shows_release_choices: false,
        },
        release: BridgeRelease {
            id: RELEASE_ID.into(),
            album_id: ALBUM_ID.into(),
            name,
            edition_terms: Vec::new(),
            media_terms: Vec::new(),
            pressing_details: Vec::new(),
            gallery_item_count: 0,
            playability: BridgeReleasePlayability::Playable,
            offers_playback: true,
            total_duration: None,
            cover,
        },
        track_list: BridgeAlbumTrackList {
            track_groups: vec![BridgeTrackGroup {
                heading: None,
                tracks: tracks.collect(),
                total_duration: None,
                second_column_start: Some(5),
            }],
            revealed_place: None,
        },
    }
}
