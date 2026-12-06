//! The device's `playback_timeline` row: what it holds of each line, what the
//! schema refuses, and what starting playback leaves.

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

fn nothing() -> PlaybackTimeline {
    PlaybackTimeline { library: None, preview: None }
}

/// The row reads back each line as written, a length unknown and a clip
/// running to its file's end included, and a line taken away is gone.
#[tokio::test]
async fn the_row_holds_each_line_as_written() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    assert_eq!(playback_timeline(&db).await.unwrap(), nothing());
    let row = PlaybackTimelineRow::new(db.clone());

    row.write(&timeline()).await.unwrap();
    assert_eq!(playback_timeline(&db).await.unwrap(), timeline());

    let mut ended = timeline();
    ended.library = None;
    ended.preview = Some(PreviewTimelinePoint {
        target: PreviewTarget::sample_range("/music/Album Title/02.flac".into(), 0, Some(88_200)),
        position_ms: 0,
        duration_ms: 2_000,
        moving: true,
        at_ms: 1_700_000_001_000,
        seeks: 0,
    });
    row.write(&ended).await.unwrap();
    assert_eq!(playback_timeline(&db).await.unwrap(), ended);
}

/// Starting playback with the library leaves no line, whether it
/// resumes the queue or not.
#[tokio::test]
async fn starting_playback_leaves_no_line() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    for resume in [true, false] {
        PlaybackTimelineRow::new(db.clone()).write(&timeline()).await.unwrap();
        settle_playback_queue(&db, resume).await.unwrap();
        assert_eq!(playback_timeline(&db).await.unwrap(), nothing(), "resume: {resume}");
    }
}

/// Each line's columns are set together; a length or an end needs its line.
#[tokio::test]
async fn the_schema_refuses_half_a_line() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    assert!(refuses(&db, TimelineTrackWithoutPositionParams {}).await);
    assert!(refuses(&db, TimelineLineWithoutMovingParams {}).await);
    assert!(refuses(&db, TimelineLineWithoutMomentParams {}).await);
    assert!(refuses(&db, TimelineLineWithoutSeekCountParams {}).await);
    assert!(refuses(&db, TimelineSeekCountWithoutLineParams {}).await);
    assert!(refuses(&db, TimelineLengthWithoutLineParams {}).await);
    assert!(refuses(&db, TimelinePreviewWithoutMovingParams {}).await);
    assert!(refuses(&db, TimelinePreviewEndWithoutPreviewParams {}).await);
}
