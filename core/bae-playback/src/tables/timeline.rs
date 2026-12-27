//! The device's `playback_timeline` row: where playback is, as lines every
//! surface that shows it moves along, put only as playback leaves a line it
//! holds, and read by their live query. Its table is `timeline.sql`.

use super::preview_target::preview_target_values;
use super::*;
use crate::PlaybackTimeline;
#[cfg(test)]
use crate::TimelinePoint;
use rusqlite::types::Value;

/// The `playback_timeline` table, whose one row [`PlaybackTimelineRow`] puts.
const TABLE: &str = "playback_timeline";

/// The writer of the `playback_timeline` row.
pub struct PlaybackTimelineRow {
    store: Store,
}

impl PlaybackTimelineRow {
    /// The writer over `store`, which puts the row playback starts with: no
    /// line.
    pub async fn new(store: Store) -> Result<Self, DbError> {
        let row = Self { store };
        row.write(&PlaybackTimeline { library: None, preview: None }).await?;
        Ok(row)
    }

    /// Put `timeline` as the row's whole value.
    pub async fn write(&self, timeline: &PlaybackTimeline) -> Result<(), DbError> {
        let row = timeline_row(timeline)?;
        self.store
            .change_host_tables(move |rows| {
                rows.put(TABLE, row);
            })
            .await
    }
}

/// The row that says `timeline`, in the order the table declares its columns.
fn timeline_row(timeline: &PlaybackTimeline) -> Result<Vec<Value>, DbError> {
    let library = timeline.library.as_ref();
    let preview = timeline.preview.as_ref().map(|preview| {
        let (path, start_sample, end_sample) = preview_target_values(&preview.target);
        (path, start_sample, end_sample, preview)
    });
    let preview = preview.as_ref();
    Ok(vec![
        SINGLETON,
        library.map(|line| line.track_id.clone()).into(),
        library.map(|line| line.position_ms).into(),
        integer_or_null(library.and_then(|line| line.duration_ms), "duration_ms")?,
        library.map(|line| line.moving).into(),
        library.map(|line| line.at_ms).into(),
        integer_or_null(library.map(|line| line.seeks), "seeks")?,
        preview.map(|clip| clip.0.clone()).into(),
        integer_or_null(preview.map(|clip| clip.1), "preview_start_sample")?,
        integer_or_null(preview.and_then(|clip| clip.2), "preview_end_sample")?,
        integer_or_null(preview.map(|clip| clip.3.position_ms), "preview_position_ms")?,
        integer_or_null(preview.map(|clip| clip.3.duration_ms), "preview_duration_ms")?,
        preview.map(|clip| clip.3.moving).into(),
        preview.map(|clip| clip.3.at_ms).into(),
        integer_or_null(preview.map(|clip| clip.3.seeks), "preview_seeks")?,
    ])
}

// The playing track's line, while the playing track has reported a position.
coven::fragment!(
    LibraryTimelineLine complete {
        track_id: String,
        position_ms: i64,
        duration_ms: Option<u64>,
        moving: bool,
        at_ms: i64,
        seeks: u64,
        library_singleton: sql
    },
    r#"
    SELECT line.singleton AS library_singleton, line.track_id, line.position_ms,
           line.duration_ms, line.moving, line.at_ms, line.seeks
    FROM playback_timeline AS line
    WHERE line.track_id IS NOT NULL AND line.position_ms IS NOT NULL
      AND line.moving IS NOT NULL AND line.at_ms IS NOT NULL AND line.seeks IS NOT NULL
"#
);

// The preview clip's line, while a preview is loaded.
coven::fragment!(
    PreviewTimelineLine complete {
        preview_path: Vec<u8>,
        preview_start_sample: u64,
        preview_end_sample: Option<u64>,
        preview_position_ms: u64,
        preview_duration_ms: u64,
        preview_moving: bool,
        preview_at_ms: i64,
        preview_seeks: u64,
        preview_singleton: sql
    },
    r#"
    SELECT line.singleton AS preview_singleton, line.preview_path, line.preview_start_sample,
           line.preview_end_sample, line.preview_position_ms, line.preview_duration_ms,
           line.preview_moving, line.preview_at_ms, line.preview_seeks
    FROM playback_timeline AS line
    WHERE line.preview_path IS NOT NULL AND line.preview_start_sample IS NOT NULL
      AND line.preview_position_ms IS NOT NULL AND line.preview_duration_ms IS NOT NULL
      AND line.preview_moving IS NOT NULL AND line.preview_at_ms IS NOT NULL
      AND line.preview_seeks IS NOT NULL
"#
);

// The singleton that carries both timelines, including when neither has a line.
coven::fragment!(
    PlaybackTimelineRowKey complete { singleton: sql },
    r#"
    SELECT line.singleton
    FROM playback_timeline AS line
"#
);

#[cfg(test)]
coven::read!(
    StoredLibraryLine,
    r#"
    SELECT line.*
    FROM @crate::tables::timeline::LibraryTimelineLine AS line
"#
);

/// The line the playback service wrote for the playing track.
#[cfg(test)]
pub(crate) async fn stored_library_line(store: &Store) -> Result<Option<TimelinePoint>, DbError> {
    let rows = store.read_rows(StoredLibraryLineParams {}).await?;
    Ok(at_most_one::<StoredLibraryLineParams, _>(rows)?.map(|row| {
        let line = row.line;
        TimelinePoint {
            track_id: line.track_id,
            position_ms: line.position_ms,
            duration_ms: line.duration_ms,
            moving: line.moving,
            at_ms: line.at_ms,
            seeks: line.seeks,
        }
    }))
}

#[cfg(test)]
coven::read!(
    TimelineEmpty { empty: bool },
    r#"
    SELECT NOT EXISTS (SELECT 1 FROM @crate::tables::timeline::LibraryTimelineLine)
           AND NOT EXISTS (SELECT 1 FROM @crate::tables::timeline::PreviewTimelineLine) AS empty
"#
);

#[cfg(test)]
#[path = "timeline_tests.rs"]
mod tests;
