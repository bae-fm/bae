//! An album of one audio file per track, laid out as an import lays out a
//! folder of track files: each track plays its file whole.

use super::*;
use bae_records::{NewReleaseFile, SeededAudio};

/// One track of an album of track files.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct FixtureTrackFile {
    pub title: String,
    /// The audio file the track plays whole.
    pub file: PathBuf,
}

impl LibraryManager {
    /// The album titled `title`, credited to `artists`, as its write inserts
    /// it, each track playing its file of `tracks` whole, the files kept at
    /// `place`, added at `added`, with the id of each track in order.
    pub(super) async fn seeded_track_files_album(
        &self,
        title: &str,
        artists: &[String],
        tracks: &[FixtureTrackFile],
        place: coven::Place,
        added: time::UtcDateTime,
        artist_rows: &mut Vec<DbArtist>,
    ) -> Result<(SeededAlbum, Vec<String>), LibraryFixtureError> {
        let mut seeded = self
            .seeded_album(
                &FixtureAlbum {
                    title: title.to_string(),
                    artists: artists.to_vec(),
                    tracks: Vec::new(),
                    cover: None,
                },
                added,
                artist_rows,
            )
            .await?;
        let release_id = seeded.release.id.clone();
        let mut audio = SeededAudio {
            files: Vec::with_capacity(tracks.len()),
            audio_formats: Vec::with_capacity(tracks.len()),
            audio_segments: Vec::with_capacity(tracks.len()),
            place,
        };
        // The fixture reads its files one at a time in one place.
        let lease = bae_store::lease_one(&self.files).await;
        for (index, track) in tracks.iter().enumerate() {
            let invalid = |detail: &str| {
                LibraryFixtureError::Invalid(format!(
                    "the album {title}'s file {}: {detail}",
                    track.file.display()
                ))
            };
            let number = u32::try_from(index + 1)
                .ok()
                .and_then(std::num::NonZeroU32::new)
                .ok_or_else(|| invalid("is past the last track number"))?;
            let probe = probe_file(&track.file, lease.place().await)
                .map_err(|error| invalid(&format!("is no audio bae plays: {error}")))?;
            let format = probe.playable_format().ok_or_else(|| invalid("is no audio bae plays"))?;
            let duration_ms = u64::try_from(probe.duration.as_millis())
                .map_err(|error| invalid(&format!("plays longer than a track can: {error}")))?;
            let file_name = track
                .file
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or_else(|| invalid("names no file"))?;

            let db_track = DbTrack {
                id: self.ids.new_id().to_string(),
                release_id: release_id.clone(),
                title: track.title.clone(),
                medium_id: seeded.medium.id.clone(),
                side: std::num::NonZeroU8::MIN,
                track_number: number,
                duration_ms,
                stated_length_ms: None,
                created_at: added,
            };
            let mut file = NewReleaseFile::new(
                &release_id,
                file_name,
                probe.content_type.clone(),
                bae_records::ReleaseFileRole::Audio,
                self.ids.new_id().to_string(),
                added,
            );
            let (audio_format, segment) = bae_records::stated_format::whole_file_track_audio(
                &db_track.id,
                &file.id,
                probe.content_type.clone(),
                &format,
                self.ids.as_ref(),
                added,
            )
            .map_err(|refused| invalid(&refused.to_string()))?;
            // What a scan reads of it, as an import records it.
            file.source_audio = Some(bae_records::source_audio::SourceAudioFile {
                layout: Some(bae_records::source_audio::SourceAudioLayout::File),
                format,
                content_type: probe.content_type.clone(),
                container: probe.container.clone(),
                duration_ms,
            });
            let attachment = coven::prepare_user_file(&track.file, &lease, |_| {})
                .await
                .map_err(|error| invalid(&error.to_string()))?;
            audio.files.push((file, attachment));
            audio.audio_formats.push(audio_format);
            audio.audio_segments.push(segment);
            seeded.tracks.push(db_track);
        }
        let track_ids = seeded.tracks.iter().map(|track| track.id.clone()).collect();
        seeded.audio = Some(audio);
        Ok((seeded, track_ids))
    }
}
