//! What the playlist boards show: the person's four playlists, and the tracks of Late night.

use std::{collections::HashMap, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeCanCreatePlaylist, BridgeCountLabel, BridgeDurationClock, BridgeDurationUnits,
    BridgeListedTrack, BridgePlaylistCard, BridgePlaylistCover, BridgePlaylistEntryRow,
    BridgePlaylistHead, BridgePlaylistListRow, BridgePlaylistSummary, BridgeSharing, BridgeStars,
    BridgeTrackDisplay, BridgeTrackRating, BridgeTrackRow,
};
use bae_gpui_fake_core::{FakeLibrary, FakePlaylistPage};

use crate::main_window::{cover, credit, person};

/// The id of the playlist that the boards open.
const LATE_NIGHT: &str = "playlist-late-night";

/// A playlist as its row shows it: id, name, track count, sharing and the albums of its cover.
type Listed = (&'static str, &'static str, u64, BridgeSharing, &'static [&'static str]);

/// The person's playlists, by name.
const LISTED: [Listed; 4] = [
    ("playlist-for-ana", "For Ana", 9, BridgeSharing::Private, &["Glass Harbor"]),
    (
        "playlist-kitchen-radio",
        "Kitchen radio",
        40,
        BridgeSharing::Household,
        &["Copper Sky", "Winter Kitchen", "Glass Harbor", "Field Recordings"],
    ),
    (
        LATE_NIGHT,
        "Late night",
        12,
        BridgeSharing::Household,
        &["Low Tide Hours", "Copper Sky", "Small Hours", "Paper Lanterns"],
    ),
    ("playlist-running", "Running", 18, BridgeSharing::Private, &["Small Hours"]),
];

/// A track of Late night: title, artist, album and length in minutes and seconds.
type Entry = (&'static str, &'static str, &'static str, u32, u32);

const ENTRIES: [Entry; 12] = [
    ("Harbor Lights", "Mara Quill", "Low Tide Hours", 4, 32),
    ("Copper Sky", "Odile Fen", "Copper Sky", 3, 58),
    ("Night Ferry", "Mara Quill", "Low Tide Hours", 4, 36),
    ("Small Hours", "Tomas Brell", "Small Hours", 6, 10),
    ("Paper Lanterns", "The Cold Assassins", "Paper Lanterns", 5, 1),
    ("Slow Morning", "Mara Quill", "Low Tide Hours", 10, 22),
    ("Harbor Wall", "Ines Varga Trio", "Glass Harbor", 3, 12),
    ("Lantern Walk", "The Cold Assassins", "Paper Lanterns", 2, 58),
    ("Copper Wire", "Odile Fen", "Copper Sky", 3, 40),
    ("Last Ferry Home", "Tomas Brell", "Small Hours", 3, 5),
    ("Salt Glass", "Ines Varga Trio", "Glass Harbor", 3, 31),
    ("Morning Tide", "Mara Quill", "Low Tide Hours", 3, 15),
];

/// Gives `library` the person's playlists, which tracks can be added to, with the page of
/// Late night.
pub(crate) fn give(library: &mut FakeLibrary) {
    let cards = LISTED.map(card);
    library.playlists.rows = cards
        .iter()
        .map(|card| BridgePlaylistListRow { playlist: card.clone(), yours: true })
        .collect();
    library.playlists.add_targets = cards.to_vec();
    library.playlists.can_create = BridgeCanCreatePlaylist { can_create: true };
    let late_night = cards.into_iter().find(|card| card.id == LATE_NIGHT);
    let card = late_night.expect("Late night is listed");
    let summary = BridgePlaylistSummary {
        owner: person(),
        yours: true,
        header_sharing: Some(card.sharing),
        total_duration: Some(BridgeDurationUnits::MinutesOnly { minutes: 54 }),
        card,
    };
    let page = FakePlaylistPage {
        head: BridgePlaylistHead { summary, empty: false },
        entries: (0..ENTRIES.len()).map(entry).collect(),
    };
    library.playlists.pages = Arc::new(HashMap::from([(LATE_NIGHT.to_owned(), page)]));
}

fn card((id, name, tracks, sharing, albums): Listed) -> BridgePlaylistCard {
    let picture = match albums {
        [album] => BridgePlaylistCover::Single { cover: Some(cover(album)) },
        _ => BridgePlaylistCover::Grid {
            covers: albums.iter().map(|album| Some(cover(album))).collect(),
        },
    };
    BridgePlaylistCard {
        id: id.into(),
        name: name.into(),
        sharing,
        track_count: BridgeCountLabel { key: "core.library.track_count".into(), count: tracks },
        cover: picture,
    }
}

/// Late night's track `index` as a list shows it, which the history boards show too.
pub(crate) fn listed_track(index: usize) -> BridgeListedTrack {
    let (title, artist, album, minutes, seconds) = ENTRIES[index];
    let display = BridgeTrackDisplay {
        title: title.into(),
        artist_line: Some(credit(artist)),
        album_id: format!("entry-album-{index}"),
        release_id: format!("entry-release-{index}"),
        album_title: album.into(),
        cover_image: Some(cover(album)),
    };
    let duration_ms = u64::from(minutes * 60 + seconds) * 1_000;
    BridgeListedTrack {
        track_id: format!("entry-track-{index}"),
        display,
        duration_clock: BridgeDurationClock::of_length(duration_ms),
        duration_ms,
        // The boards rate the first track five stars.
        rating: BridgeTrackRating::Stars { mine: (index == 0).then_some(BridgeStars::Five) },
    }
}

fn entry(index: usize) -> BridgePlaylistEntryRow {
    BridgePlaylistEntryRow {
        position_id: format!("position-{index}"),
        track_row: BridgeTrackRow { track: listed_track(index), current: None },
        number: index as u64 + 1,
        can_move_up: index > 0,
        can_move_down: index < ENTRIES.len() - 1,
    }
}
