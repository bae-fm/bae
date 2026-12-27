//! The device's `playback_timeline` row: what the writer puts of each line, and
//! what it puts as playback starts.

use super::*;
use crate::tables::tests::*;
use crate::{PlaybackTimeline, PreviewTimelinePoint, TimelinePoint};
use bae_track_audio::PreviewTarget;

fn timeline() -> PlaybackTimeline {
    PlaybackTimeline {
        library: Some(TimelinePoint {
            track_id: "track-1".to_string(),
            // Through the pregap.
            position_ms: -1_500,
            duration_ms: None,
            moving: true,
            at_ms: 1_700_000_000_000,
            seeks: 2,
        }),
        preview: Some(PreviewTimelinePoint {
            target: PreviewTarget::sample_range("/music/Album Title/01.flac".into(), 44_100, None),
            position_ms: 2_500,
            duration_ms: 30_000,
            moving: false,
            at_ms: 1_700_000_000_250,
            seeks: 1,
        }),
    }
}

/// A new writer, as each start of playback with the library makes, puts a row
/// with no line.
#[tokio::test]
async fn a_new_writer_puts_a_row_with_no_line() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let row = PlaybackTimelineRow::new(db.clone()).await.unwrap();
    row.write(&timeline()).await.unwrap();

    PlaybackTimelineRow::new(db.clone()).await.unwrap();

    assert!(db.read_row(TimelineEmptyParams {}).await.unwrap().empty);
}

/// Fail on a row the writer puts of `timeline` that `playback_timeline`'s own
/// table refuses.
fn assert_the_row_is_accepted(timeline: &PlaybackTimeline) {
    let row = timeline_row(timeline).unwrap();
    assert_the_table_accepts(include_str!("timeline.sql"), "playback_timeline", row);
}

#[test]
fn the_table_accepts_a_row_with_both_lines() {
    assert_the_row_is_accepted(&timeline());
}

#[test]
fn the_table_accepts_a_row_with_no_line() {
    assert_the_row_is_accepted(&PlaybackTimeline { library: None, preview: None });
}
