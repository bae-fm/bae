//! What the playback boards show: the library of the history, playlist and activity boards
//! too, and each state of the bar and of casting.

use std::time::Duration;

use bae_gpui_bae_kit::{
    BridgeAirPlayCode, BridgeAirPlayCodeAsked, BridgeAirPlayCodeRefused, BridgeAirPlayCodeRequest,
    BridgeAudioOutputProblem, BridgeCountdown, BridgeDurationClock, BridgeError,
    BridgeErrorCategory, BridgeListedCastReceiver, BridgeListedTrack, BridgeLoadingTrack,
    BridgeNowPlayingDisplay, BridgePlaybackContext, BridgePlaybackErrorReason,
    BridgePlaybackPauseReason, BridgePlaybackSourceKind, BridgePlaybackValueState,
    BridgeQueueEntry, BridgeRendererKind, BridgeSideHeading, BridgeSidePausePrompt, BridgeStars,
    BridgeTrackBuffered, BridgeTrackBufferedChange, BridgeTrackDisplay, BridgeTrackRating,
    BridgeTrackSpan,
};
use bae_gpui_fake_core::{fake_now, FakeCode, FakeLibrary, FakeUpcomingAnswer};

use crate::{
    library::idle,
    main_window::{
        self, answer_cover, cover, credit, playing_track, show_grid, ALBUM, ALBUM_ID,
        PLAYING_TRACK_ID, RELEASE_ID,
    },
    playlists,
    settings::playback::receiver,
};

/// The main window's library with eight albums in the grid, on a device that plays
/// [`PLAYING_TRACK_ID`].
pub fn library() -> FakeLibrary {
    let mut library = main_window::library();
    show_grid(&mut library, &[main_window::GRID, main_window::MORE].concat(), None);
    playlists::give(&mut library);
    library
}

/// The library on a device that has played nothing.
pub fn nothing_played() -> FakeLibrary {
    idle(library())
}

/// The library while the track waits for the cloud, with a little of it downloaded.
pub fn waiting_on_cloud() -> FakeLibrary {
    let mut library = library();
    let track = BridgeLoadingTrack::Prepared { track: playing_track() };
    library.playback = BridgePlaybackValueState::Loading { track, waits_on_storage: true };
    library.buffered = vec![BridgeTrackBufferedChange {
        key: PLAYING_TRACK_ID.into(),
        value: Some(BridgeTrackBuffered { ranges: vec![BridgeTrackSpan { start: 0., end: 0.04 }] }),
    }];
    library
}

/// The library after side A ended. The next side starts on its own after a countdown of 12
/// seconds where `counts_down`, and waits for Play where not.
pub fn side_ended(counts_down: bool) -> FakeLibrary {
    let mut library = library();
    let countdown = counts_down.then(|| BridgeCountdown {
        key: "core.playback.pause.side_ended.countdown".into(),
        until: fake_now() + Duration::from_millis(11_950),
    });
    let prompt = BridgeSidePausePrompt {
        id: "side-pause".into(),
        ended: BridgeSideHeading::Sided { side_letter: "A".into() },
        countdown,
    };
    let reason = BridgePlaybackPauseReason::SideEnded { prompt };
    library.playback = BridgePlaybackValueState::Paused { track: playing_track(), reason };
    library
}

/// The library while it plays on the Living Room receiver, which takes a volume from bae
/// where `takes_volume`, with the two other receivers found.
pub fn casting(takes_volume: bool) -> FakeLibrary {
    let mut library = library();
    // The receiver fetches the track, so the bar shows no download of it.
    library.buffered = Vec::new();
    let receivers = [
        ("Living Room", BridgeRendererKind::Cast, "192.0.2.10", true),
        ("Den receiver", BridgeRendererKind::Dlna, "192.0.2.11", false),
    ];
    let listed = receivers.map(|(name, kind, address, is_casting)| {
        let mut listed = receiver(name, kind, None, address, is_casting);
        listed.receiver.takes_volume = takes_volume || !is_casting;
        listed
    });
    library.set_receivers(listed.into_iter().chain([kitchen()]).collect());
    library
}

/// Kitchen, the AirPlay receiver that the pairing boards cast to, while playback is not on it.
fn kitchen() -> BridgeListedCastReceiver {
    receiver("Kitchen", BridgeRendererKind::AirPlay, None, "192.0.2.12", false)
}

/// The library on a device that finds [`kitchen`] alone and plays on none.
fn finds_kitchen() -> FakeLibrary {
    let library = library();
    library.set_receivers(vec![kitchen()]);
    library
}

/// What a receiver asks on its first pairing: a code of the kind `code`, which the person is to
/// enter as `entered`. The receiver refuses the first code entered where `refuses_first` says
/// why.
pub fn code_asked(
    code: BridgeAirPlayCode,
    entered: &str,
    refuses_first: Option<BridgeAirPlayCodeRefused>,
) -> FakeCode {
    let why = BridgeAirPlayCodeAsked::FirstPairing;
    let request = BridgeAirPlayCodeRequest { code, why, last_try: None };
    FakeCode { request, entered: entered.into(), refuses_first }
}

/// [`finds_kitchen`], where the receiver asks for a code while a cast to it connects, as
/// [`code_asked`] states it.
pub fn kitchen_asks(
    code: BridgeAirPlayCode,
    entered: &str,
    refuses_first: Option<BridgeAirPlayCodeRefused>,
) -> FakeLibrary {
    let mut library = finds_kitchen();
    library.receiver_codes = vec![code_asked(code, entered, refuses_first)];
    library
}

/// [`finds_kitchen`], where the receiver refuses a cast because it takes no more PIN attempts.
pub fn kitchen_locked_out() -> FakeLibrary {
    let mut library = finds_kitchen();
    let receiver = kitchen().receiver.name;
    let category = BridgeErrorCategory::AirPlayLockedOut { receiver };
    library.cast_outcome = Err(BridgeError::diagnostic(category, "The fixture refuses the cast"));
    library
}

/// Why playback failed where [`kitchen`] no longer accepts this device.
pub fn pairing_lost() -> BridgePlaybackErrorReason {
    let receiver = kitchen().receiver;
    let problem = BridgeAudioOutputProblem::AirPlayPairingLost { receiver };
    BridgePlaybackErrorReason::AudioOutput { problem }
}

/// A track that the person has given no stars.
const UNRATED: BridgeTrackRating = BridgeTrackRating::Stars { mine: None };

/// A track of the queue: its title, album, length and rating.
type Queued = (&'static str, &'static str, u64, BridgeTrackRating);

/// The tracks the person queued.
const UP_NEXT: [Queued; 2] =
    [("Margins", "Northbound", 295_000, UNRATED), ("Night Ferry", "Driftwood", 276_000, UNRATED)];

/// The tracks of [`ALBUM`] that follow.
const UPCOMING: [Queued; 5] = [
    ("Tin Roof", ALBUM, 341_000, UNRATED),
    ("Margins", ALBUM, 295_000, UNRATED),
    (
        "Weather Report Card",
        ALBUM,
        276_000,
        BridgeTrackRating::Stars { mine: Some(BridgeStars::Three) },
    ),
    ("Old Dog", ALBUM, 177_000, UNRATED),
    ("Night Ferry", ALBUM, 276_000, UNRATED),
];

/// The queue's entries of `queued`, whose ids start with `id`.
fn entries(id: &str, queued: &[Queued]) -> Vec<BridgeQueueEntry> {
    let entry = |(position, (title, album, duration_ms, rating)): (usize, &Queued)| {
        let display = BridgeTrackDisplay {
            title: (*title).into(),
            artist_line: Some(credit("Mara Quill")),
            album_id: ALBUM_ID.into(),
            release_id: RELEASE_ID.into(),
            album_title: (*album).into(),
            cover_image: Some(cover(album)),
        };
        BridgeQueueEntry {
            entry_id: format!("{id}-{position}"),
            track: BridgeListedTrack {
                track_id: format!("{id}-track-{position}"),
                display,
                duration_clock: BridgeDurationClock::of_length(*duration_ms),
                duration_ms: *duration_ms,
                rating: *rating,
            },
        }
    };
    queued.iter().enumerate().map(entry).collect()
}

/// The library while it plays [`ALBUM`], with the tracks the person queued and those that
/// follow.
pub fn queue() -> FakeLibrary {
    let mut library = library();
    for album in ["Northbound", "Driftwood"] {
        answer_cover(&library, album);
    }
    library.playing_from = Some(BridgePlaybackContext {
        kind: BridgePlaybackSourceKind::Release,
        source_title: Some(ALBUM.into()),
    });
    library.up_next = Ok(entries("up-next", &UP_NEXT));
    library.upcoming = Some(FakeUpcomingAnswer::Entries(entries("upcoming", &UPCOMING)));
    library
}

/// The tracks the person picked from three albums.
const PICKED: [Queued; 3] = [
    ("Tin Roof", ALBUM, 341_000, UNRATED),
    ("Margins", "Northbound", 295_000, UNRATED),
    ("Night Ferry", "Driftwood", 276_000, UNRATED),
];

/// The library while it plays the tracks the person picked, with nothing queued.
pub fn these_tracks() -> FakeLibrary {
    let mut library = queue();
    library.playing_from =
        Some(BridgePlaybackContext { kind: BridgePlaybackSourceKind::Tracks, source_title: None });
    library.up_next = Ok(Vec::new());
    library.upcoming = Some(FakeUpcomingAnswer::Entries(entries("upcoming", &PICKED)));
    library
}

/// The library on a queue with nothing to come.
pub fn nothing_up_next() -> FakeLibrary {
    let mut library = library();
    library.upcoming = Some(FakeUpcomingAnswer::Entries(Vec::new()));
    library
}

/// The queue with nothing queued, whose read of what follows failed after two tracks of
/// three.
pub fn tail_failed() -> FakeLibrary {
    let mut library = queue();
    library.up_next = Ok(Vec::new());
    let error = BridgeError::diagnostic(BridgeErrorCategory::DatabaseBusy, "database is locked");
    let entries = entries("upcoming", &UPCOMING[..3]);
    library.upcoming = Some(FakeUpcomingAnswer::FailsAfter { entries, read: 2, error });
    library
}

/// The queue while the library no longer holds the track that plays.
pub fn track_removed() -> FakeLibrary {
    let mut library = queue();
    let mut track = playing_track();
    track.display = BridgeNowPlayingDisplay::Removed;
    library.playback = BridgePlaybackValueState::Playing { track };
    library
}
