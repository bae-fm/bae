//! The device's `playback_level` row: how loud playback is, which the slider
//! and the mute button show and the next start plays at. Its table is
//! `level.sql`.

use super::*;
use crate::Volume;
use bae_store::WriteStatements;

/// The volume the person set and whether playback is muted.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlaybackLevel {
    /// What the slider shows, muted or not, and what unmuting plays at.
    pub volume: Volume,
    pub is_muted: bool,
}

impl PlaybackLevel {
    /// The level a listener hears: silent while muted.
    pub fn audible(self) -> Volume {
        if self.is_muted {
            Volume::SILENT
        } else {
            self.volume
        }
    }

    /// The level that the row's columns store.
    fn stored(volume: f32, is_muted: bool) -> Result<Self, DbError> {
        let volume = Volume::new(volume)
            .ok_or_else(|| DbError::unreadable("playback_level.volume", volume))?;
        Ok(Self { volume, is_muted })
    }
}

// The volume the person set and whether playback is muted.
coven::fragment!(
    VolumeAndMute complete { volume: f32, is_muted: bool },
    r#"
    SELECT level.volume, level.is_muted
    FROM playback_level AS level
    WHERE level.singleton = 1
"#
);

coven::read!(
    LevelNow,
    r#"
    SELECT level.*
    FROM @crate::tables::level::VolumeAndMute AS level
"#
);

/// The volume the person set and whether playback is muted.
pub async fn playback_level(store: &Store) -> Result<PlaybackLevel, DbError> {
    let level = store.read_row(LevelNowParams {}).await?.level;
    PlaybackLevel::stored(level.volume, level.is_muted)
}

// A volume above zero lifts a mute, and zero leaves the mute as it is.
coven::write!(
    SetVolume(volume: f32) { volume: f32, is_muted: bool },
    r#"
    UPDATE playback_level
    SET volume = :volume, is_muted = is_muted AND :volume = 0
    RETURNING volume, is_muted
"#
);

/// Write `volume`, which unmutes a muted player when it is above zero, and
/// return the level the row then says.
pub async fn set_volume(store: &Store, volume: Volume) -> Result<PlaybackLevel, DbError> {
    store
        .call(move |sql| {
            let row = sql.returning_one(&SetVolumeParams { volume: volume.get() })?;
            PlaybackLevel::stored(row.volume, row.is_muted)
        })
        .await
}

coven::write!(
    SetMuted(is_muted: bool) { volume: f32, is_muted: bool },
    r#"
    UPDATE playback_level SET is_muted = :is_muted
    WHERE is_muted <> :is_muted
    RETURNING volume, is_muted
"#
);

/// Write whether playback is muted, and return the level the row then says,
/// `None` when it said so already.
pub async fn set_muted(store: &Store, is_muted: bool) -> Result<Option<PlaybackLevel>, DbError> {
    store
        .call(move |sql| {
            sql.returning_optional(&SetMutedParams { is_muted })?
                .map(|row| PlaybackLevel::stored(row.volume, row.is_muted))
                .transpose()
        })
        .await
}

// The volume full and unmuted.
coven::write!(ResetPlaybackLevel, r#"UPDATE playback_level SET volume = 1.0, is_muted = 0"#);

/// Reset the level to full and unmuted.
pub(super) fn reset_playback_level_on(sql: &bae_store::BulkContext<'_>) -> rusqlite::Result<()> {
    sql.run(&ResetPlaybackLevelParams {})?;
    Ok(())
}

/// Plant damage for a test: the table `playback_level` is gone, so the volume
/// and mute can't be written or read.
#[cfg(any(test, feature = "test-utils"))]
pub fn lose_playback_level_for_test(directory: &std::path::Path) {
    bae_store::test_fixtures::planted_damage::plant_in_library_file(
        directory,
        "playback_level",
        "DROP TABLE playback_level;",
    );
}

/// Plant damage for a test: every write of the volume and the mute of the
/// library stored under `directory` fails, as a full disk fails it, and both
/// can still be read.
#[cfg(any(test, feature = "test-utils"))]
pub fn fail_level_writes_for_test(directory: &std::path::Path) {
    bae_store::test_fixtures::planted_damage::plant_in_library_file(
        directory,
        "playback_level",
        "CREATE TRIGGER fail_playback_level_write BEFORE UPDATE ON playback_level \
         BEGIN SELECT RAISE(ABORT, 'the disk is full'); END;",
    );
}

#[cfg(test)]
#[path = "level_tests.rs"]
mod tests;
