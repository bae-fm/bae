//! An audio file stored as a fixture track's whole audio.

use super::*;
use bae_records::NewReleaseFile;

/// One audio file stored as a track's whole audio: its release file row, the
/// user's file it reads, and the track's format and segment over it.
pub(super) struct StoredTrackFile {
    pub(super) file: NewReleaseFile,
    pub(super) attachment: coven::PreparedUserFile,
    pub(super) audio_format: bae_records::DbAudioFormat,
    pub(super) segment: bae_records::DbAudioSegment,
}

impl LibraryManager {
    /// The rows that store the audio file at `path`, which `probe` read as
    /// `format`, as the whole audio of the track `track_id` of `release_id`,
    /// as an import stores a folder of track files. The error says what
    /// refused it.
    #[allow(clippy::too_many_arguments)]
    pub(super) async fn store_track_file(
        &self,
        lease: &coven::FileLease,
        path: &std::path::Path,
        release_id: &str,
        track_id: &str,
        probe: &bae_audio::ProbeResult,
        format: &bae_types::audio_format::AudioFormat,
        file_name: &str,
        added: time::UtcDateTime,
    ) -> Result<StoredTrackFile, String> {
        let duration_ms = u64::try_from(probe.duration.as_millis())
            .map_err(|error| format!("plays longer than a track can: {error}"))?;
        let mut file = NewReleaseFile::new(
            release_id,
            file_name,
            probe.content_type.clone(),
            bae_records::ReleaseFileRole::Audio,
            self.ids.new_id().to_string(),
            added,
        );
        let (audio_format, segment) = bae_records::stated_format::whole_file_track_audio(
            track_id,
            &file.id,
            probe.content_type.clone(),
            format,
            self.ids.as_ref(),
            added,
        )
        .map_err(|refused| refused.to_string())?;
        // What a scan reads of it, as an import records it.
        file.source_audio = Some(bae_records::source_audio::SourceAudioFile {
            layout: Some(bae_records::source_audio::SourceAudioLayout::File),
            format: format.clone(),
            content_type: probe.content_type.clone(),
            container: probe.container.clone(),
            duration_ms,
        });
        let attachment = coven::prepare_user_file(path, lease, |_| {})
            .await
            .map_err(|error| error.to_string())?;
        Ok(StoredTrackFile { file, attachment, audio_format, segment })
    }
}
