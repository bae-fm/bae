//! A playing album of one audio file per track, laid out as an import lays
//! out a folder of track files: each track plays its file whole.

use super::super::track_file::TrackFile;
use super::*;
use bae_records::SeededAudio;

impl LibraryManager {
    /// `playing` as the album its write inserts, each track playing its file
    /// of `tracks` whole, added at `added`, and the id of the track playback
    /// is on.
    pub(super) async fn seeded_track_files_album(
        &self,
        playing: &FixturePlaying,
        tracks: &[FixturePlayingTrack],
        added: time::UtcDateTime,
        artists: &mut Vec<DbPerson>,
    ) -> Result<(SeededAlbum, String), LibraryFixtureError> {
        let mut seeded = self.seeded_album(
            &FixtureAlbum {
                title: playing.title.clone(),
                artists: playing.artists.clone(),
                tracks: FixtureTracks::OneDisc(Vec::new()),
                cover: None,
            },
            added,
            artists,
        )?;
        let mut release = self
            .seeded_release(&seeded.album, &FixtureTracks::OneDisc(Vec::new()), None, added)
            .await?;
        let mut audio = SeededAudio {
            files: Vec::with_capacity(tracks.len()),
            audio_formats: Vec::with_capacity(tracks.len()),
            audio_segments: Vec::with_capacity(tracks.len()),
        };
        let mut current = None;
        // The fixture reads its files one at a time in one place.
        let lease = bae_store::lease_one(&self.files).await;
        for (index, track) in tracks.iter().enumerate() {
            let invalid = |detail: &str| {
                LibraryFixtureError::Invalid(format!(
                    "the playing album's file {}: {detail}",
                    track.file.display()
                ))
            };
            let probe = probe_file(&track.file, lease.place().await)
                .map_err(|error| invalid(&format!("is no audio bae plays: {error}")))?;
            let format = probe.playable_format().ok_or_else(|| invalid("is no audio bae plays"))?;
            let file_name = track
                .file
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or_else(|| invalid("names no file"))?;
            let source = TrackFile {
                title: &track.title,
                path: &track.file,
                file_name,
                probe: &probe,
                format: &format,
            };
            // The album's one disc.
            let id = self
                .lay_track_file(&lease, &mut release, &mut audio, 0, index, &source, added)
                .await
                .map_err(|detail| invalid(&detail))?;
            if index + 1 == playing.track as usize {
                current = Some(id);
            }
        }
        let current = current.ok_or_else(|| {
            LibraryFixtureError::Invalid(format!(
                "the playing album holds no track {}",
                playing.track
            ))
        })?;
        release.audio = Some(audio);
        seeded.releases.push(release);
        Ok((seeded, current))
    }
}
