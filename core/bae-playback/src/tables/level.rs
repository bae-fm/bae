//! The device's `playback_level` row: the volume and mute playback resumes at.
//! Its table is `level.sql`.

use super::*;
use bae_store::WriteStatements;

coven::fragment!(
    KeptLevel complete { volume: f32, is_muted: bool },
    r#"
    SELECT level.volume, level.is_muted
    FROM playback_level AS level
    WHERE level.singleton = 1
"#
);

impl KeptLevel {
    /// The volume and whether it is muted.
    pub(super) fn into_level(self) -> Result<(crate::Volume, bool), DbError> {
        let volume = crate::Volume::new(self.volume)
            .ok_or_else(|| DbError::unreadable("playback_level.volume", self.volume))?;
        Ok((volume, self.is_muted))
    }
}

coven::read!(
    PlaybackLevel,
    r#"
    SELECT kept.*
    FROM @crate::tables::level::KeptLevel AS kept
"#
);

/// The kept volume and mute, which resuming playback restores.
pub async fn playback_level(store: &Store) -> Result<(crate::Volume, bool), DbError> {
    store.read_row(PlaybackLevelParams {}).await?.kept.into_level()
}

coven::write!(
    SetPlaybackLevel(volume: f32, is_muted: bool),
    r#"UPDATE playback_level SET volume = :volume, is_muted = :is_muted"#
);

/// Keep `volume` and `is_muted` for the next start.
pub(super) async fn keep_level(store: &Store, volume: f32, is_muted: bool) -> Result<(), DbError> {
    store
        .call(move |sql| {
            sql.run(&SetPlaybackLevelParams { volume, is_muted })?;
            Ok(())
        })
        .await
}

// The volume full and unmuted.
coven::write!(ResetPlaybackLevel, r#"UPDATE playback_level SET volume = 1.0, is_muted = 0"#);

/// Reset the kept level to full and unmuted.
pub(super) fn reset_playback_level_on(sql: &bae_store::BulkContext<'_>) -> rusqlite::Result<()> {
    sql.run(&ResetPlaybackLevelParams {})?;
    Ok(())
}

/// Plant damage for a test: the table `playback_level` is gone, so the volume
/// and mute can't be kept or read.
#[cfg(any(test, feature = "test-utils"))]
pub fn lose_playback_level_for_test(directory: &std::path::Path) {
    bae_store::test_fixtures::planted_damage::plant_in_library_file(
        directory,
        "playback_level",
        "DROP TABLE playback_level;",
    );
}
