use super::*;
use bae_bridge_shared::fast_value_stream::StreamValues;

/// The playing track's held stretches are held under its track's key, and
/// nothing is held while no track plays.
#[test]
fn a_tracks_held_stretches_are_held_under_its_track() {
    let held = track_buffered_held(Some(bae_playback::TrackBuffered {
        track_id: "track-1".into(),
        ranges: vec![bae_playback::TrackSpan { start: 0.0, end: 0.25 }],
    }));
    assert_eq!(
        held,
        HashMap::from([(
            b"track-1".to_vec(),
            BridgeFastValue::TrackBuffered {
                buffered: crate::types::BridgeTrackBuffered {
                    ranges: vec![crate::types::BridgeTrackSpan { start: 0.0, end: 0.25 }],
                },
            },
        )])
    );
    assert!(track_buffered_held(None).is_empty());
}

/// A line's bar is written under the line's number as decimal text, the key
/// each app builds from `BridgeActivityLine`, and a line's failed read takes
/// away that line's bar only.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: it builds the stream its test feeds, as the screens module does"
)]
fn each_activity_line_writes_its_bar_under_its_number() {
    use bae_app_base::{ActivityBarChange, ActivityLine};
    let values = StreamValues::new();
    let writer = StreamWriter::new(values.clone());
    write_activity_bar(
        &writer,
        bae_store::live_results::Counted::uncounted(ActivityBarChange {
            line: ActivityLine::Uploads,
            bar: Ok(0.25),
        }),
    );
    write_activity_bar(
        &writer,
        bae_store::live_results::Counted::uncounted(ActivityBarChange {
            line: ActivityLine::Pins,
            bar: Ok(0.625),
        }),
    );
    write_activity_bar(
        &writer,
        bae_store::live_results::Counted::uncounted(ActivityBarChange {
            line: ActivityLine::MovingToThisDevice,
            bar: Ok(0.0),
        }),
    );
    assert_eq!(values.latest(b"0"), Some(BridgeFastValue::BatchShare { fraction: 0.25 }));
    assert_eq!(values.latest(b"1"), Some(BridgeFastValue::BatchShare { fraction: 0.625 }));
    assert_eq!(values.latest(b"2"), Some(BridgeFastValue::BatchShare { fraction: 0.0 }));

    let failure = bae_store::DbError::Io(std::io::Error::other("the read failed"));
    write_activity_bar(
        &writer,
        bae_store::live_results::Counted::uncounted(ActivityBarChange {
            line: ActivityLine::Pins,
            bar: Err(failure),
        }),
    );
    assert_eq!(values.latest(b"1"), None);
    assert_eq!(values.latest(b"0"), Some(BridgeFastValue::BatchShare { fraction: 0.25 }));
}
