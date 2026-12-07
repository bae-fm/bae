//! An audio file laid over a fixture track as its whole audio, as an import
//! lays out a folder of track files.

use super::*;
use bae_records::{NewReleaseFile, SeededAudio};

/// The audio file a fixture track plays whole, and what a probe read of it.
pub(super) struct TrackFile<'a> {
    pub(super) title: &'a str,
    pub(super) path: &'a std::path::Path,
    /// The name its release file carries.
    pub(super) file_name: &'a str,
    pub(super) probe: &'a bae_audio::ProbeResult,
    pub(super) format: &'a bae_types::audio_format::AudioFormat,
}

impl LibraryManager {
    /// Add the track at `index` (from 0) of the medium at `disc` (from 0) of
    /// `seeded`'s release, after the release's tracks so far, playing `track`
    /// whole, to `seeded` and to its `audio`: the track's row, its
    /// release file, its audio format and its segment. Returns the track's
    /// id. The error says what refused it.
    pub(super) async fn lay_track_file(
        &self,
        lease: &coven::FileLease,
        seeded: &mut SeededAlbum,
        audio: &mut SeededAudio,
        disc: usize,
        index: usize,
        track: &TrackFile<'_>,
        added: time::UtcDateTime,
    ) -> Result<String, String> {
        let number = u32::try_from(index + 1)
            .ok()
            .and_then(std::num::NonZeroU32::new)
            .ok_or("is past the last track number")?;
        let duration_ms = u64::try_from(track.probe.duration.as_millis())
            .map_err(|error| format!("plays longer than a track can: {error}"))?;
        let db_track = DbTrack {
            id: self.ids.new_id().to_string(),
            release_id: seeded.release.id.clone(),
            title: track.title.to_string(),
            medium_id: seeded.mediums[disc].id.clone(),
            side: std::num::NonZeroU8::MIN,
            track_number: number,
            duration_ms,
            stated_length_ms: None,
            created_at: added,
        };
        let mut file = NewReleaseFile::new(
            &seeded.release.id,
            track.file_name,
            track.probe.content_type.clone(),
            bae_records::ReleaseFileRole::Audio,
            self.ids.new_id().to_string(),
            added,
        );
        let (audio_format, segment) = bae_records::stated_format::whole_file_track_audio(
            &db_track.id,
            &file.id,
            track.probe.content_type.clone(),
            track.format,
            self.ids.as_ref(),
            added,
        )
        .map_err(|refused| refused.to_string())?;
        // What a scan reads of it, as an import records it.
        file.source_audio = Some(bae_records::source_audio::SourceAudioFile {
            layout: Some(bae_records::source_audio::SourceAudioLayout::File),
            format: track.format.clone(),
            content_type: track.probe.content_type.clone(),
            container: track.probe.container.clone(),
            duration_ms,
        });
        let attachment = coven::prepare_user_file(track.path, lease, |_| {})
            .await
            .map_err(|error| error.to_string())?;
        audio.files.push((file, attachment));
        audio.audio_formats.push(audio_format);
        audio.audio_segments.push(segment);
        let id = db_track.id.clone();
        seeded.tracks.push(db_track);
        Ok(id)
    }
}
