//! The library that the main window's boards draw under an open surface: four albums with
//! their covers, and the fourth track of Low Tide Hours playing.

use std::time::UNIX_EPOCH;

use bae_gpui_bae_kit::{
    BridgeAlbum, BridgeAlbumAppearance, BridgeAlbumsList, BridgeAlbumsListRows, BridgeCreditLine,
    BridgeCreditedName, BridgeDurationClock, BridgeImageRef, BridgeLibraryImageType,
    BridgeListedTrack, BridgeMemberRef, BridgeNowPlayingDisplay, BridgeNowPlayingTrack,
    BridgePlaybackTimeline, BridgePlaybackValueState, BridgePlayingTrack, BridgeRendererKind,
    BridgeTimelinePoint, BridgeTrackBuffered, BridgeTrackBufferedChange, BridgeTrackDisplay,
    BridgeTrackRating, BridgeTrackSpan,
};
use bae_gpui_fake_core::{
    fake_alone, fake_now, FakeAlbumBrowse, FakeBridgeHost, FakeLibrary, OwedAnswers,
};

use crate::{board_picture_bytes, settings::playback::receiver};

/// The album that the boards open and play.
pub const ALBUM: &str = "Low Tide Hours";
pub const ALBUM_ID: &str = "album-low-tide-hours";
pub const RELEASE_ID: &str = "release-low-tide-hours";
/// The track that plays, the fourth of [`ALBUM`].
pub const PLAYING_TRACK_ID: &str = "track-4";

const ARTIST: &str = "Mara Quill";
const PLAYING_TITLE: &str = "Low Tide Hours";
const PLAYING_MS: u64 = 303_000;

/// The albums of the boards' grid, newest first.
const GRID: [(&str, &str, &str, &str, i32); 4] = [
    (ALBUM_ID, RELEASE_ID, ALBUM, ARTIST, 1992),
    ("album-2", "release-2", "Paper Lanterns", "The Cold Assassins", 1971),
    ("album-3", "release-3", "Glass Harbor", "Ines Varga Trio", 1959),
    ("album-4", "release-4", "Copper Sky", "Odile Fen", 1972),
];

/// The line that credits `artist` alone.
pub fn credit(artist: &str) -> BridgeCreditLine {
    let name = BridgeCreditedName { name: artist.into(), join: None, link: None };
    BridgeCreditLine { names: vec![name] }
}

/// The cover of the board picture `title`, which [`library`] answers.
pub fn cover(title: &str) -> BridgeImageRef {
    BridgeImageRef {
        id: title.into(),
        version: "1".into(),
        image_type: BridgeLibraryImageType::Cover,
    }
}

/// The grid's album `title`, as its card and its page's head show it.
pub fn grid_album(title: &str) -> BridgeAlbum {
    let (id, release, title, artist, year) =
        GRID.into_iter().find(|album| album.2 == title).expect("the grid has the album");
    BridgeAlbum {
        id: id.into(),
        title: title.into(),
        year: Some(year),
        is_compilation: false,
        artist_line: credit(artist),
        primary_release_id: release.into(),
        cover: Some(cover(title)),
    }
}

/// The library of the boards, on a device that plays [`PLAYING_TRACK_ID`].
pub fn library() -> FakeLibrary {
    let mut library = FakeLibrary::new("library-1");
    let rows: Vec<_> = GRID
        .iter()
        .map(|album| BridgeAlbumAppearance {
            album: grid_album(album.2),
            primary_release_unplayable: false,
            display_artist_line: Some(credit(album.3)),
        })
        .collect();
    let listed = move |list| match list {
        BridgeAlbumsList::AlbumGrid { .. } => BridgeAlbumsListRows::Albums { rows: rows.clone() },
        BridgeAlbumsList::Artists { .. } => BridgeAlbumsListRows::Artists { rows: Vec::new() },
        BridgeAlbumsList::Composers { .. } => BridgeAlbumsListRows::Composers { rows: Vec::new() },
    };
    library.browse = FakeAlbumBrowse::new(OwedAnswers::default(), listed, Vec::new());
    for album in GRID {
        let picture = board_picture_bytes(album.2);
        library.images.answer_library_image_at_every_size(&cover(album.2), picture);
    }
    let person = BridgeMemberRef {
        member: "member-1".into(),
        name: "Ana".into(),
        initials: "A".into(),
        avatar_version: None,
    };
    library.set_members(Ok(fake_alone(person)));
    // Casting turned on and a receiver found, so the bar offers Play on….
    library.config.as_mut().expect("the fixture has settings").cast_enabled = true;
    let kind = BridgeRendererKind::Cast;
    let living_room = receiver("Living Room", kind, None, "192.0.2.10", false);
    library.set_receivers(vec![living_room]);
    library.publish_volume(0.7);
    library.playback = BridgePlaybackValueState::Playing { track: playing_track() };
    library.buffered = vec![BridgeTrackBufferedChange {
        key: PLAYING_TRACK_ID.into(),
        value: Some(BridgeTrackBuffered { ranges: vec![BridgeTrackSpan { start: 0., end: 0.6 }] }),
    }];
    library
}

/// Has the core of `host`'s first library say where the playing track stands, at 1:42.
pub fn publish_position(host: &FakeBridgeHost) {
    let at = fake_now().duration_since(UNIX_EPOCH).expect("a time past 1970");
    let point = BridgeTimelinePoint {
        track_id: PLAYING_TRACK_ID.into(),
        position_ms: 102_000,
        duration_ms: Some(PLAYING_MS),
        moving: false,
        at_ms: i64::try_from(at.as_millis()).expect("milliseconds fit"),
        seeks: 0,
    };
    let timeline = BridgePlaybackTimeline { library: Some(point), preview: None };
    host.libraries[0].publish_timeline(timeline);
}

fn playing_track() -> BridgeNowPlayingTrack {
    let track = BridgeListedTrack {
        track_id: PLAYING_TRACK_ID.into(),
        display: BridgeTrackDisplay {
            title: PLAYING_TITLE.into(),
            artist_line: credit(ARTIST),
            album_id: ALBUM_ID.into(),
            release_id: RELEASE_ID.into(),
            album_title: ALBUM.into(),
            cover_image: Some(cover(ALBUM)),
        },
        duration_clock: BridgeDurationClock::of_length(PLAYING_MS),
        duration_ms: PLAYING_MS,
        rating: BridgeTrackRating::Hidden,
    };
    BridgeNowPlayingTrack {
        track: BridgePlayingTrack {
            track_id: PLAYING_TRACK_ID.into(),
            duration_ms: Some(PLAYING_MS),
        },
        display: BridgeNowPlayingDisplay::Library { track },
    }
}
