use super::*;
use crate::progress::{PlaybackPosition, PreviewPosition};

const START_MS: i64 = 1_700_000_000_000;

fn at(ms: i64) -> UtcDateTime {
    bae_util::timestamp::from_unix_timestamp_millis(START_MS + ms).unwrap()
}

fn position_moving(track_id: &str, position_ms: i64, motion: PositionMotion) -> PlaybackPositions {
    PlaybackPositions {
        library: Some(PlaybackPosition {
            track_id: track_id.into(),
            position_ms,
            duration_ms: Some(200_000),
            motion,
            seeks: 0,
        }),
        preview: None,
    }
}

fn position(track_id: &str, position_ms: i64) -> PlaybackPositions {
    position_moving(track_id, position_ms, PositionMotion::Output)
}

fn track(track_id: &str) -> crate::PlayingTrack {
    crate::PlayingTrack { track_id: track_id.into(), duration_ms: Some(200_000) }
}

fn playing(track_id: &str) -> PlaybackValues {
    PlaybackValues {
        state: PlaybackState::Playing { track: track(track_id) },
        ..PlaybackValues::initial()
    }
}

fn paused(track_id: &str) -> PlaybackValues {
    PlaybackValues {
        state: PlaybackState::Paused {
            track: track(track_id),
            reason: crate::PlaybackPauseReason::Manual,
        },
        ..PlaybackValues::initial()
    }
}

/// The library line's position, whether it moves, and the moment it was true,
/// from the test's start.
fn line(timeline: &PlaybackTimeline) -> (i64, bool, i64) {
    let point = timeline.library.as_ref().expect("a library line");
    (point.position_ms, point.moving, point.at_ms - START_MS)
}

/// Reports along the line a playing track was told say nothing; the first
/// position and a pause each tell a new line, with the moment it was true.
#[test]
fn reports_on_the_line_tell_nothing() {
    let mut fold = TimelineFold::new();
    let values = playing("track-1");

    let first = fold.next(&position("track-1", 10_000), &values, at(0));
    assert_eq!(line(&first.expect("the first position is a line")), (10_000, true, 0));

    for tick in 1..=8 {
        let elapsed = tick * 250;
        assert_eq!(
            fold.next(&position("track-1", 10_000 + elapsed), &values, at(elapsed)),
            None,
            "a report where the line puts it tells nothing"
        );
    }

    let paused = fold.next(&position("track-1", 12_000), &paused("track-1"), at(2_000));
    assert_eq!(line(&paused.expect("a pause is a new line")), (12_000, false, 2_000));
}

/// An output's position more than 50 ms off the line tells the line again; one
/// within it does not.
#[test]
fn an_outputs_position_off_its_line_by_more_than_50_ms_tells_it_again() {
    let mut fold = TimelineFold::new();
    let values = playing("track-1");
    fold.next(&position("track-1", 10_000), &values, at(0));

    assert_eq!(fold.next(&position("track-1", 10_300), &values, at(250)), None);
    let late = fold.next(&position("track-1", 10_449), &values, at(500));
    assert_eq!(line(&late.expect("51 ms off leaves the line")), (10_449, true, 500));
}

/// A receiver's position is on its line up to a second off it.
#[test]
fn a_receivers_position_is_on_its_line_within_a_second() {
    let mut fold = TimelineFold::new();
    let values = playing("track-1");
    let at_receiver = |ms| position_moving("track-1", ms, PositionMotion::Receiver);
    fold.next(&at_receiver(10_000), &values, at(0));

    assert_eq!(fold.next(&at_receiver(11_900), &values, at(1_000)), None);
    let jumped = fold.next(&at_receiver(13_100), &values, at(2_000));
    assert_eq!(line(&jumped.expect("1.1 s off leaves the line")), (13_100, true, 2_000));
}

/// A position that stays where it is tells a standing line, and the output
/// playing on from it a moving one.
#[test]
fn a_held_position_stands_until_the_output_plays_on() {
    let mut fold = TimelineFold::new();
    let values = playing("track-1");

    let held = fold
        .next(&position_moving("track-1", 10_000, PositionMotion::Held), &values, at(0))
        .expect("the first position is a line");
    assert_eq!(line(&held), (10_000, false, 0));
    let flowing = fold.next(&position("track-1", 10_000), &values, at(40));
    assert_eq!(line(&flowing.expect("audio flowing is a new line")), (10_000, true, 40));
}

/// A seek playback has taken starts a new line with its count, even where the
/// line already puts the track.
#[test]
fn a_taken_seek_starts_a_line_with_its_count() {
    let mut fold = TimelineFold::new();
    let values = playing("track-1");
    fold.next(&position("track-1", 10_000), &values, at(0));

    let mut taken = position("track-1", 10_250);
    taken.library.as_mut().unwrap().seeks = 1;
    let line = fold.next(&taken, &values, at(250)).expect("a taken seek is a new line");
    assert_eq!(line.library.expect("a library line").seeks, 1);
}

/// Another track and no track: each is told.
#[test]
fn another_track_and_none_are_told() {
    let mut fold = TimelineFold::new();
    fold.next(&position("track-1", 10_000), &playing("track-1"), at(0));

    let next = fold
        .next(&position("track-2", -1_500), &playing("track-2"), at(500))
        .expect("another track is a new line");
    let point = next.library.expect("the next track's line");
    assert_eq!((point.track_id.as_str(), point.position_ms), ("track-2", -1_500));

    let stopped = fold
        .next(&PlaybackPositions::initial(), &PlaybackValues::initial(), at(800))
        .expect("no track is told");
    assert_eq!(stopped.library, None);
}

/// A playing pregap is one moving line at a negative position; the track's
/// time reaching its start is the next line.
#[test]
fn a_pregap_moves_on_one_line_and_the_start_is_the_next() {
    let mut fold = TimelineFold::new();
    let values = playing("track-1");

    let pregap = fold
        .next(&position("track-1", -3_000), &values, at(0))
        .expect("the pregap's first position is a line");
    assert_eq!(line(&pregap), (-3_000, true, 0));
    for tick in 1..12 {
        let elapsed = tick * 250;
        assert_eq!(
            fold.next(&position("track-1", -3_000 + elapsed), &values, at(elapsed)),
            None,
            "the pregap playing on tells nothing"
        );
    }

    let started = fold
        .next(&position("track-1", 0), &values, at(3_000))
        .expect("the track's start is a new line");
    assert_eq!(line(&started), (0, true, 3_000));
    assert_eq!(
        fold.next(&position("track-1", 1_000), &values, at(4_000)),
        None,
        "the track plays on its line"
    );
}

/// Audio past the track's length holds at the length, which is where the line
/// holds too.
#[test]
fn audio_past_the_length_stays_on_the_line() {
    let mut fold = TimelineFold::new();
    let values = playing("track-1");
    fold.next(&position("track-1", 199_900), &values, at(0));

    assert_eq!(fold.next(&position("track-1", 200_000), &values, at(250)), None);
    assert_eq!(fold.next(&position("track-1", 200_000), &values, at(2_000)), None);
}

/// A position of a track the state does not play is not moving.
#[test]
fn a_position_of_a_track_not_playing_does_not_move() {
    let mut fold = TimelineFold::new();
    let timeline = fold.next(&position("track-2", 0), &playing("track-1"), at(0)).unwrap();
    assert_eq!(line(&timeline), (0, false, 0));
}

/// The preview clip's line moves, stands and counts seeks as a track's does.
#[test]
fn the_previews_line_moves_and_stands_as_a_tracks_does() {
    let mut fold = TimelineFold::new();
    let target = PreviewTarget::sample_range("/music/Album Title/01.flac".into(), 0, None);
    let preview = |position_ms, motion| PlaybackPositions {
        library: None,
        preview: Some(PreviewPosition {
            target: target.clone(),
            duration_ms: 30_000,
            position_ms,
            motion,
            seeks: 0,
        }),
    };
    let values = PlaybackValues {
        preview: PreviewState::Playing { target: target.clone(), duration_ms: 30_000 },
        ..PlaybackValues::initial()
    };

    let loading = fold.next(&preview(0, PositionMotion::Held), &values, at(0)).unwrap();
    assert!(!loading.preview.unwrap().moving);
    let flowing = fold.next(&preview(0, PositionMotion::Output), &values, at(100)).unwrap();
    let point = flowing.preview.unwrap();
    assert_eq!((point.moving, point.at_ms - START_MS), (true, 100));
    assert_eq!(fold.next(&preview(250, PositionMotion::Output), &values, at(350)), None);
}
