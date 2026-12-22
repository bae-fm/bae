use bae_bridge_shared::BridgePlayOutcome;

use super::{strings, PlayOutcomeLine};

#[test]
fn a_play_that_played_everything_shows_nothing() {
    assert_eq!(BridgePlayOutcome::Playing.shown(&strings("en-US")), None);
}

#[test]
fn a_start_track_that_is_gone_says_nothing_played() {
    let shown = BridgePlayOutcome::StartMissing.shown(&strings("en-US")).expect("start missing");
    assert_eq!(shown.line, "That track is no longer there, so nothing played.");
}

#[test]
fn what_a_play_left_out_is_counted() {
    let strings = strings("en-US");
    let tracks = BridgePlayOutcome::PlayingWithoutTracks { count: 2 };
    let releases = BridgePlayOutcome::PlayingWithoutReleases { count: 1 };
    assert_eq!(
        tracks.shown(&strings).expect("tracks left out").line,
        "2 tracks are not in the library and were left out"
    );
    assert_eq!(
        releases.shown(&strings).expect("release left out").line,
        "1 album has no tracks and was left out"
    );
}
