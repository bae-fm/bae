//! The position lines of the playing track and the preview.

use bae_bridge_shared::BridgePreviewTarget;
use bae_store::{DbError, Store};

coven::fragment!(
    LibraryLine {
        duration_ms: Option<u64>, position_ms: i64, moving: bool, at_ms: i64, seeks: u64,
        singleton: sql,
    }
    record BridgeTimelinePoint { track_id, position_ms, duration_ms, moving, at_ms, seeks },
    r#"
    SELECT line.track_id, line.position_ms, line.duration_ms, line.moving, line.at_ms,
           line.seeks, line.library_singleton AS singleton
    FROM @bae_playback::tables::timeline::LibraryTimelineLine AS line
"#
);

coven::fragment!(
    PreviewLine {
        preview_path: Vec<u8>, preview_start_sample: u64, preview_end_sample: Option<u64>,
        preview_position_ms: u64, preview_duration_ms: u64, preview_moving: bool,
        preview_at_ms: i64, preview_seeks: u64, singleton: sql,
    }
    record BridgePreviewTimelinePoint {
        target: bae_bridge_shared::BridgePreviewTarget =
            crate::reads::playback::timeline::preview_target(
                preview_path, preview_start_sample, preview_end_sample
            )?,
        position_ms = preview_position_ms,
        duration_ms = preview_duration_ms,
        moving = preview_moving,
        at_ms = preview_at_ms,
        seeks = preview_seeks,
    },
    r#"
    SELECT line.preview_path, line.preview_start_sample, line.preview_end_sample,
           line.preview_position_ms, line.preview_duration_ms, line.preview_moving,
           line.preview_at_ms, line.preview_seeks, line.preview_singleton AS singleton
    FROM @bae_playback::tables::timeline::PreviewTimelineLine AS line
"#
);

coven::read!(
    Timeline record Option<BridgePlaybackTimeline> { library, preview },
    r#"
    SELECT library.*, preview.*
    FROM @bae_playback::tables::timeline::PlaybackTimelineRowKey AS clock
    LEFT JOIN @crate::reads::playback::timeline::LibraryLine AS library
           ON library.singleton = clock.singleton
    LEFT JOIN @crate::reads::playback::timeline::PreviewLine AS preview
           ON preview.singleton = clock.singleton
"#
);

fn preview_target(
    path: Vec<u8>,
    start: u64,
    end: Option<u64>,
) -> Result<BridgePreviewTarget, DbError> {
    Ok(BridgePreviewTarget::from_core(bae_playback::tables::read_preview_target(path, start, end)?))
}

pub(crate) fn subscribe(store: &Store) -> coven::LiveQuery<BridgePlaybackTimeline, DbError> {
    store.subscribe(TimelineParams {}).process(|rows| {
        Ok(TimelineRow::records(rows)?.ok_or(rusqlite::Error::QueryReturnedNoRows)?)
    })
}
