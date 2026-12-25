//! The library that the main window's boards draw under an open surface: four albums with
//! their covers, and a track playing, the fourth of Low Tide Hours on most boards.

use std::time::UNIX_EPOCH;

use bae_gpui_bae_kit::{
    BridgeAlbum, BridgeAlbumAppearance, BridgeCoverImageSource, BridgeCreditLine,
    BridgeCreditedName, BridgeDurationClock, BridgeImageRef, BridgeLibraryImageType,
    BridgeListedTrack, BridgeMemberRef, BridgeNowPlayingDisplay, BridgeNowPlayingTrack,
    BridgePlaybackTimeline, BridgePlaybackValueState, BridgePlayingTrack, BridgeRendererKind,
    BridgeTimelinePoint, BridgeTrackBuffered, BridgeTrackBufferedChange, BridgeTrackDisplay,
    BridgeTrackRating, BridgeTrackSpan,
};
use bae_gpui_fake_core::{fake_alone, fake_now, FakeBridgeHost, FakeLibrary};

use crate::{
    album::editor,
    board_picture_bytes,
    library::{people, Listing},
    settings::playback::receiver,
};

/// The album that the boards open and play.
pub const ALBUM: &str = "Low Tide Hours";
pub const ALBUM_ID: &str = "album-low-tide-hours";
pub const RELEASE_ID: &str = "release-low-tide-hours";
/// The track that plays, the fourth of [`ALBUM`].
pub const PLAYING_TRACK_ID: &str = "track-4";

const ARTIST: &str = "Mara Quill";

/// A track that plays, and how far the player has got with it.
pub(crate) struct Playing {
    pub(crate) track_id: &'static str,
    pub(crate) title: &'static str,
    pub(crate) album: GridAlbum,
    pub(crate) duration_ms: u64,
    pub(crate) position_ms: i64,
    /// The share of the track that the player has.
    pub(crate) buffered: f64,
}

/// The track that [`library`] plays.
const FOURTH_TRACK: Playing = Playing {
    track_id: PLAYING_TRACK_ID,
    title: "Low Tide Hours",
    album: LOW_TIDE_HOURS,
    duration_ms: 303_000,
    position_ms: 102_000,
    buffered: 0.6,
};

/// The track that plays where this computer cannot play [`ALBUM`].
const NORTHBOUND: Playing = Playing {
    track_id: "track-northbound",
    title: "Northbound",
    album: editor::ALBUM,
    duration_ms: 291_000,
    position_ms: 88_000,
    buffered: 0.3,
};

/// An album of a grid.
#[derive(Clone, Copy)]
pub struct GridAlbum {
    pub id: &'static str,
    pub release_id: &'static str,
    pub title: &'static str,
    pub artist: &'static str,
    pub year: i32,
}

/// [`ALBUM`] as the grid has it.
pub const LOW_TIDE_HOURS: GridAlbum =
    GridAlbum { id: ALBUM_ID, release_id: RELEASE_ID, title: ALBUM, artist: ARTIST, year: 1992 };

/// The albums of the boards' grid, newest first.
pub(crate) const GRID: [GridAlbum; 4] = [
    LOW_TIDE_HOURS,
    GridAlbum {
        id: "album-2",
        release_id: "release-2",
        title: "Paper Lanterns",
        artist: "The Cold Assassins",
        year: 1971,
    },
    GridAlbum {
        id: "album-3",
        release_id: "release-3",
        title: "Glass Harbor",
        artist: "Ines Varga Trio",
        year: 1959,
    },
    GridAlbum {
        id: "album-4",
        release_id: "release-4",
        title: "Copper Sky",
        artist: "Odile Fen",
        year: 1972,
    },
];

/// The albums that follow [`GRID`] in the boards' grid of eight.
pub(crate) const MORE: [GridAlbum; 4] = [
    GridAlbum {
        id: "album-5",
        release_id: "release-5",
        title: "Long Weekend",
        artist: "The Cold Assassins",
        year: 1976,
    },
    GridAlbum {
        id: "album-6",
        release_id: "release-6",
        title: "Field Recordings",
        artist: "Mara Quill",
        year: 1979,
    },
    GridAlbum {
        id: "album-7",
        release_id: "release-7",
        title: "Winter Kitchen",
        artist: "Odile Fen",
        year: 1971,
    },
    GridAlbum {
        id: "album-8",
        release_id: "release-8",
        title: "Small Hours",
        artist: "Tomas Brell",
        year: 1965,
    },
];

/// The person the boards' library belongs to.
pub(crate) fn person() -> BridgeMemberRef {
    BridgeMemberRef {
        member: "member-1".into(),
        name: "Ana".into(),
        initials: "A".into(),
        avatar_version: None,
    }
}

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

/// The grid's `album`, as its card and its page's head show it.
pub fn grid_album(album: GridAlbum) -> BridgeAlbum {
    BridgeAlbum {
        id: album.id.into(),
        title: album.title.into(),
        year: Some(album.year),
        is_compilation: false,
        artist_line: credit(album.artist),
        primary_release_id: album.release_id.into(),
        cover: Some(cover(album.title)),
    }
}

/// Has `library` list `albums` in its grid, each under its cover. This computer cannot
/// play the album whose id is `unplayable`.
pub(crate) fn show_grid(library: &mut FakeLibrary, albums: &[GridAlbum], unplayable: Option<&str>) {
    let rows: Vec<_> = albums
        .iter()
        .map(|&album| BridgeAlbumAppearance {
            album: grid_album(album),
            primary_release_unplayable: unplayable == Some(album.id),
            display_artist_line: Some(credit(album.artist)),
        })
        .collect();
    library.browse = Listing { albums: rows, ..Listing::default() }.browse();
    for album in albums {
        answer_cover(library, album.title);
    }
}

/// Has `library` answer the cover of the board picture `title` at every size.
pub(crate) fn answer_cover(library: &FakeLibrary, title: &str) {
    answer_library_picture(library, &cover(title), board_picture_bytes(title));
}

/// Has `library` answer its picture `image` with `picture` at every size.
pub(crate) fn answer_library_picture(
    library: &FakeLibrary,
    image: &BridgeImageRef,
    picture: Vec<u8>,
) {
    let source = BridgeCoverImageSource::Library { image: image.clone() };
    library.images.answer_picture_at_every_size(&source, Ok(Some(picture)));
}

/// The library of the boards, on a device that plays [`PLAYING_TRACK_ID`].
pub fn library() -> FakeLibrary {
    library_beginning_with(LOW_TIDE_HOURS)
}

/// [`library`] with `first` as the first album of its grid, for the boards that open
/// another album while the same track plays.
pub fn library_beginning_with(first: GridAlbum) -> FakeLibrary {
    grid_library(first, None, &FOURTH_TRACK)
}

/// [`library`] where this computer cannot play [`ALBUM`], so that another album's track
/// plays.
pub fn library_without_the_first() -> FakeLibrary {
    grid_library(LOW_TIDE_HOURS, Some(ALBUM_ID), &NORTHBOUND)
}

/// The boards' library with `first` as the first album of its grid, while `playing` plays.
/// This computer cannot play the album whose id is `unplayable`.
fn grid_library(first: GridAlbum, unplayable: Option<&str>, playing: &Playing) -> FakeLibrary {
    let mut library = FakeLibrary::new("library-1");
    let grid: Vec<_> = [first].into_iter().chain(GRID.into_iter().skip(1)).collect();
    show_grid(&mut library, &grid, unplayable);
    library.set_members(Ok(fake_alone(person())));
    // Casting turned on and a receiver found, so the bar offers Play on….
    library.config.as_mut().expect("the fixture has settings").cast_enabled = true;
    let kind = BridgeRendererKind::Cast;
    let living_room = receiver("Living Room", kind, None, "192.0.2.10", false);
    library.set_receivers(vec![living_room]);
    library.publish_volume(0.7);
    play(&mut library, playing);
    library
}

/// Has `library` play `playing`.
pub(crate) fn play(library: &mut FakeLibrary, playing: &Playing) {
    // The bar draws the playing album's cover, whether or not the grid has it.
    answer_cover(library, playing.album.title);
    library.playback = BridgePlaybackValueState::Playing { track: now_playing(playing) };
    let held = BridgeTrackSpan { start: 0., end: playing.buffered };
    library.buffered = vec![BridgeTrackBufferedChange {
        key: playing.track_id.into(),
        value: Some(BridgeTrackBuffered { ranges: vec![held] }),
    }];
}

/// Has the core of `host`'s first library say where the track that it plays stands: 1:28
/// into the track of [`library_without_the_first`], 1:12 into the track of the people
/// boards, and 1:42 into another. A library that plays nothing says no place.
pub fn publish_position(host: &FakeBridgeHost) {
    match &host.libraries[0].playback {
        BridgePlaybackValueState::Stopped => {}
        BridgePlaybackValueState::Playing { track } => {
            let playing = [&FOURTH_TRACK, &NORTHBOUND, &people::PLAYING]
                .into_iter()
                .find(|playing| playing.track_id == track.track.track_id)
                .expect("the track that plays is one of the boards'");
            publish(host, playing, playing.position_ms);
        }
        _ => publish_position_at(host, FOURTH_TRACK.position_ms),
    }
}

/// Has the core of `host`'s first library say where the track of [`library`] stands, at
/// `position_ms`.
pub fn publish_position_at(host: &FakeBridgeHost, position_ms: i64) {
    publish(host, &FOURTH_TRACK, position_ms);
}

fn publish(host: &FakeBridgeHost, playing: &Playing, position_ms: i64) {
    let at = fake_now().duration_since(UNIX_EPOCH).expect("a time past 1970");
    let point = BridgeTimelinePoint {
        track_id: playing.track_id.into(),
        position_ms,
        duration_ms: Some(playing.duration_ms),
        moving: false,
        at_ms: i64::try_from(at.as_millis()).expect("milliseconds fit"),
        seeks: 0,
    };
    let timeline = BridgePlaybackTimeline { library: Some(point), preview: None };
    host.libraries[0].publish_timeline(timeline);
}

/// What core says of [`PLAYING_TRACK_ID`] as it plays.
pub(crate) fn playing_track() -> BridgeNowPlayingTrack {
    now_playing(&FOURTH_TRACK)
}

fn now_playing(playing: &Playing) -> BridgeNowPlayingTrack {
    let Playing { track_id, title, album, duration_ms, .. } = *playing;
    let track = BridgeListedTrack {
        track_id: track_id.into(),
        display: BridgeTrackDisplay {
            title: title.into(),
            artist_line: Some(credit(album.artist)),
            album_id: album.id.into(),
            release_id: album.release_id.into(),
            album_title: album.title.into(),
            cover_image: Some(cover(album.title)),
        },
        duration_clock: BridgeDurationClock::of_length(duration_ms),
        duration_ms,
        rating: BridgeTrackRating::Stars { mine: None },
    };
    BridgeNowPlayingTrack {
        track: BridgePlayingTrack { track_id: track_id.into(), duration_ms: Some(duration_ms) },
        display: BridgeNowPlayingDisplay::Library { track },
    }
}
