//! The album a fixture's library is playing, laid out in the library as an
//! import lays out its audio, and the resume row playback starts from.

use super::*;

#[cfg(desktop)]
mod cue_sheet;

/// The album a [`LibraryFixture`]'s library is playing, added after its
/// albums.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct FixturePlaying {
    pub title: String,
    /// Who the album is credited to, in credit order: at least one.
    pub artists: Vec<String>,
    /// The album's audio and how its tracks lay over it.
    #[serde(flatten)]
    pub audio: FixturePlayingAudio,
    /// The number of the track playback is on, from 1.
    pub track: u32,
    /// How far into that track's stream playback is: its pregap, where it
    /// has one, then the track.
    pub position_ms: u64,
}

/// The audio of a [`FixturePlaying`] album, which also titles its tracks.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FixturePlayingAudio {
    /// A CUE sheet titling each track with a `TITLE` line and naming its
    /// audio with `FILE` lines, beside the sheet. Only a desktop reads a
    /// sheet.
    #[cfg(desktop)]
    CueSheet(PathBuf),
    /// One audio file for each track, in track order.
    TrackFiles(Vec<FixtureTrackFile>),
}

impl LibraryManager {
    /// `playing` as the album its write inserts, added at `added`, and the
    /// id of the track playback is on.
    pub(super) async fn seeded_playing_album(
        &self,
        playing: &FixturePlaying,
        added: time::UtcDateTime,
        artists: &mut Vec<DbArtist>,
    ) -> Result<(SeededAlbum, String), LibraryFixtureError> {
        match &playing.audio {
            #[cfg(desktop)]
            FixturePlayingAudio::CueSheet(sheet) => {
                self.seeded_cue_album(playing, sheet, added, artists).await
            }
            FixturePlayingAudio::TrackFiles(tracks) => {
                let (album, track_ids) = self
                    .seeded_track_files_album(
                        &playing.title,
                        &playing.artists,
                        tracks,
                        coven::Place::Cloud,
                        added,
                        artists,
                    )
                    .await?;
                let current = usize::try_from(playing.track)
                    .ok()
                    .and_then(|number| number.checked_sub(1))
                    .and_then(|index| track_ids.get(index))
                    .ok_or_else(|| {
                        LibraryFixtureError::Invalid(format!(
                            "the playing album holds no track {}",
                            playing.track
                        ))
                    })?;
                Ok((album, current.clone()))
            }
        }
    }

    /// Have playback resume `release_id` at `track_id`, `position_ms` into
    /// its stream, as playback leaves its queue and resume row when it pauses
    /// there: the release fills the queue from that track.
    pub async fn write_resume_point(
        &self,
        release_id: &str,
        track_id: String,
        position_ms: Option<u64>,
    ) -> Result<(), LibraryFixtureError> {
        let tables = bae_playback::tables::PlaybackQueueTables::new(self.store.clone());
        let filled = tables
            .fill(bae_playback::tables::ContextFill::Release {
                release_id: release_id.to_string(),
                start: bae_playback::tables::ReleaseStart::Track(track_id.clone()),
            })
            .await
            .map_err(LibraryError::from)?;
        let bae_playback::tables::ContextFilled::Playing { current, .. } = filled else {
            return Err(LibraryFixtureError::Invalid(format!(
                "the playing track {track_id} on release {release_id}"
            )));
        };
        let row = bae_playback::tables::PlaybackResumeRow { current: Some(current), position_ms };
        tables.save_playback_state(&row).await.map_err(LibraryError::from)?;
        Ok(())
    }
}
