//! What the history boards show: two people's plays of today and yesterday.

use bae_gpui_bae_kit::{
    BridgeDay, BridgeHistoryMember, BridgeHistoryPlay, BridgeHistoryShown, BridgeListCountExtra,
    BridgeMemberRef,
};
use bae_gpui_fake_core::FakeLibrary;

use crate::{main_window::person, playback, playlists::listed_track};

/// A play: when it started, in seconds since 1970, the day of November 2023 it started on in
/// UTC, and whether Ben played it in place of Ana.
type Play = (i64, u8, bool);

/// The plays of Late night's first five tracks, newest first, on the day that the fake
/// computer's clock shows and the day before.
const PLAYS: [Play; 5] = [
    (1_699_998_060, 14, false),
    (1_699_997_820, 14, true),
    (1_699_997_520, 14, false),
    (1_699_913_640, 13, true),
    (1_699_913_280, 13, false),
];

/// The id of the other person of the library, who has the filter of one board.
const BEN: &str = "member-2";

fn ben() -> BridgeMemberRef {
    BridgeMemberRef {
        member: BEN.into(),
        name: "Ben".into(),
        initials: "B".into(),
        avatar_version: None,
    }
}

/// What History's menu says while it shows the plays of Ben, where `bens`, or everyone's.
fn menu(bens: bool) -> BridgeListCountExtra {
    let members = [person(), ben()].map(|member| BridgeHistoryMember {
        chosen: bens && member.member == BEN,
        member: member.member,
        name: member.name,
    });
    let shown = if bens {
        BridgeHistoryShown::Member { name: ben().name }
    } else {
        BridgeHistoryShown::Everyone
    };
    BridgeListCountExtra::History { members: members.into(), shown }
}

fn play((index, &(started_at, day, bens)): (usize, &Play)) -> BridgeHistoryPlay {
    BridgeHistoryPlay {
        id: format!("play-{index}"),
        track: listed_track(index),
        started_at: started_at * 1_000,
        played_on: BridgeDay { year: 2023, month: 11, day },
        opens_day: index == 0 || PLAYS[index - 1].1 != day,
        member: if bens { ben() } else { person() },
    }
}

/// The library with the two people's plays.
pub fn library() -> FakeLibrary {
    let library = playback::library();
    let plays = PLAYS.iter().enumerate().map(play).collect();
    library.history.give(None, plays, menu(false));
    library
}

/// The library where nobody has played anything.
pub fn no_plays() -> FakeLibrary {
    let library = playback::library();
    library.history.give(None, Vec::new(), menu(false));
    library
}

/// The library with the two people's plays, of which Ben has none to show.
pub fn none_from_ben() -> FakeLibrary {
    let library = library();
    library.history.give(Some(BEN), Vec::new(), menu(true));
    library
}
