//! The device-local `playback_state` row: where playback stood, so a restart
//! resumes it.

use super::*;
use bae_store::WriteStatements;

/// The single device-local `playback_state` row: where playback stood, so a
/// restart resumes it. The queue it plays from is in the queue tables, and
/// the volume it plays at in `playback_level`.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaybackResumeRow {
    /// The queue entry playing, `None` when its track was deleted.
    pub current: Option<crate::QueueEntry>,
    /// How far into the current track's stream it had played.
    pub position_ms: Option<u64>,
}

// The `playback_state` row.
coven::fragment!(
    SavedResume { position_ms: Option<u64>, id: sql },
    r#"
    SELECT saved.id, saved.current_entry, saved.current_track_id, saved.position_ms
    FROM playback_state AS saved
    WHERE saved.id = 'current'
"#
);

impl SavedResume {
    /// The row, or why the entry it names can't be read.
    fn into_row(self) -> Result<PlaybackResumeRow, DbError> {
        let current = match self.current_entry.zip(self.current_track_id) {
            Some((entry, track_id)) => Some(crate::QueueEntry {
                id: entry.parse().map_err(|problem: String| {
                    DbError::unreadable("playback_state.current_entry", problem)
                })?,
                track_id,
            }),
            None => None,
        };
        Ok(PlaybackResumeRow { current, position_ms: self.position_ms })
    }
}

#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    StoredResume,
    r#"
    SELECT saved.*
    FROM @crate::tables::resume::SavedResume AS saved
"#
);

// Whether a resume row is stored.
coven::read!(
    ResumeStored { stored: bool },
    r#"
    SELECT EXISTS(SELECT 1 FROM @crate::tables::resume::SavedResume AS saved) AS stored
"#
);

// What a playback service takes up as it starts: the resume row while one is
// stored, and how many tracks the context lane holds, played or not.
coven::read!(
    PlaybackStartRead { context_tracks: u64 },
    r#"
    SELECT saved.*, lane.context_tracks
    FROM (SELECT COUNT(*) AS context_tracks FROM playback_context) AS lane
    LEFT JOIN @crate::tables::resume::SavedResume AS saved ON 1
"#
);

/// What a playback service takes up as it starts.
#[derive(Debug)]
pub struct PlaybackStart {
    /// The resume row, `None` when none is stored.
    pub resume: Option<PlaybackResumeRow>,
    /// How many tracks the context lane holds, played or not.
    pub context_tracks: u64,
}

/// Read what a playback service takes up as it starts.
pub async fn playback_start(store: &Store) -> Result<PlaybackStart, DbError> {
    let row = store.read_row(PlaybackStartReadParams {}).await?;
    Ok(PlaybackStart {
        resume: row.saved.map(SavedResume::into_row).transpose()?,
        context_tracks: row.context_tracks,
    })
}

coven::write!(
    SaveResume(
        current_entry: Option<&'p str>,
        current_track_id: Option<&'p str>,
        position_ms: Option<u64>,
    ),
    r#"
    INSERT OR REPLACE INTO playback_state (id, current_entry, current_track_id, position_ms)
    VALUES ('current', :current_entry, :current_track_id, :position_ms)
"#
);

coven::write!(DeleteResume, r#"DELETE FROM playback_state"#);

/// Write the single device-local `playback_state` row (id = 'current'),
/// replacing any existing one. Never synced.
pub(super) fn save_resume_on(
    sql: &WriteContext<'_>,
    state: &PlaybackResumeRow,
) -> Result<(), DbError> {
    let (current_entry, current_track_id) = match &state.current {
        Some(current) => (Some(current.id.to_string()), Some(current.track_id.as_str())),
        None => (None, None),
    };
    sql.run(&SaveResumeParams {
        current_entry: current_entry.as_deref(),
        current_track_id,
        position_ms: state.position_ms,
    })?;
    Ok(())
}

/// Whether a resume row is stored.
pub(super) fn resume_stored_on(sql: &impl bae_store::ReadStatements) -> Result<bool, DbError> {
    Ok(bae_store::statement_row(sql, &ResumeStoredParams {})?.stored)
}

/// Read the device-local `playback_state` row, `None` when none is stored.
#[cfg(any(test, feature = "test-utils"))]
pub async fn load_playback_state(store: &Store) -> Result<Option<PlaybackResumeRow>, DbError> {
    playback_state_of(store.read_rows(StoredResumeParams {}).await?)
}

/// Follow the device-local `playback_state` row as `load_playback_state`
/// reads it.
#[cfg(any(test, feature = "test-utils"))]
pub fn subscribe_playback_state(
    store: &Store,
) -> coven::LiveQuery<Option<PlaybackResumeRow>, bae_store::DbError> {
    store.subscribe(StoredResumeParams {}).process(playback_state_of)
}

/// The `playback_state` row among `rows`, `None` when none is stored.
#[cfg(any(test, feature = "test-utils"))]
fn playback_state_of(rows: Vec<StoredResumeRow>) -> Result<Option<PlaybackResumeRow>, DbError> {
    bae_store::at_most_one::<StoredResumeParams, _>(rows)?
        .map(|row| row.saved.into_row())
        .transpose()
}

/// Plant damage for a test: the resume row names an entry no queue entry id
/// parses from, so reading it fails.
#[cfg(any(test, feature = "test-utils"))]
pub fn plant_unreadable_resume_row_for_test(directory: &std::path::Path) {
    bae_store::test_fixtures::planted_damage::plant_in_library_file(
        directory,
        "playback_state",
        "PRAGMA foreign_keys = OFF; \
         INSERT OR REPLACE INTO playback_state (id, current_entry, current_track_id, position_ms) \
         VALUES ('current', 'not an entry id', 'a-track', 1000);",
    );
}
