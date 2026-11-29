//! A playing album of one audio file per track, laid out as an import lays
//! out a folder of track files: each track plays its file whole.

use super::*;
use bae_records::{
    DbAudioFormat, DbAudioSegment, DbAudioSegmentRole, NewReleaseFile, SeededAudio, SegmentSpan,
};

impl LibraryManager {
    /// `playing` as the album its write inserts, each track playing its file
    /// of `tracks` whole, added at `added`, and the id of the track playback
    /// is on.
    pub(super) async fn seeded_track_files_album(
        &self,
        playing: &FixturePlaying,
        tracks: &[FixturePlayingTrack],
        added: time::UtcDateTime,
        artists: &mut Vec<DbArtist>,
    ) -> Result<(SeededAlbum, String), LibraryFixtureError> {
        let mut seeded = self
            .seeded_album(
                &FixtureAlbum {
                    title: playing.title.clone(),
                    artists: playing.artists.clone(),
                    tracks: Vec::new(),
                    cover: None,
                },
                added,
                artists,
            )
            .await?;
        let release_id = seeded.release.id.clone();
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
            if number.get() == playing.track {
                current = Some(db_track.id.clone());
            }
            let mut file = NewReleaseFile::new(
                &release_id,
                file_name,
                probe.content_type.clone(),
                bae_records::ReleaseFileRole::Audio,
                self.ids.new_id().to_string(),
                added,
            );
            // What a scan reads of it, as an import records it.
            file.source_audio = Some(bae_records::source_audio::SourceAudioFile {
                layout: Some(bae_records::source_audio::SourceAudioLayout::File),
                format,
                content_type: probe.content_type.clone(),
                container: probe.container.clone(),
                duration_ms,
            });
            let audio_format = DbAudioFormat::new(
                &db_track.id,
                probe.content_type.clone(),
                probe.sample_rate,
                probe.bits_per_sample.and_then(std::num::NonZeroU32::new),
                probe.channels,
                self.ids.new_id().to_string(),
                added,
            );
            let span = SegmentSpan::whole_file();
            audio.audio_segments.push(DbAudioSegment {
                id: self.ids.new_id().to_string(),
                audio_format_id: audio_format.id.clone(),
                segment_index: 0,
                role: DbAudioSegmentRole::Main,
                file_id: file.id.clone(),
                start_sample: span.start_sample,
                end_sample: span.end_sample,
                start_byte: span.start_byte,
                end_byte: span.end_byte,
                created_at: added,
            });
            let attachment = coven::prepare_user_file(&track.file, &lease, |_| {})
                .await
                .map_err(|error| invalid(&error.to_string()))?;
            audio.files.push((file, attachment));
            audio.audio_formats.push(audio_format);
            seeded.tracks.push(db_track);
        }
        let current = current.ok_or_else(|| {
            LibraryFixtureError::Invalid(format!(
                "the playing album holds no track {}",
                playing.track
            ))
        })?;
        seeded.audio = Some(audio);
        Ok((seeded, current))
    }
}
