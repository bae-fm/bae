//! The audio of a fixture album's tracks: each track plays a second of silent
//! CD audio (16-bit, 44.1 kHz, two channels), stored as an import stores a
//! folder of track files, so every screen the core serves for an imported
//! album, the release editor among them, works on a fixture album.

use super::*;
use bae_records::SeededAudio;

use track_file::StoredTrackFile;

/// A WAV file's bytes: `seconds` of silent stereo 16-bit CD audio.
pub(super) fn silent_wav(seconds: u32) -> Vec<u8> {
    let data_size: u32 = 44_100 * seconds * 4;
    let mut wav = Vec::with_capacity(44 + data_size as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_size).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&44_100u32.to_le_bytes());
    wav.extend_from_slice(&(44_100u32 * 4).to_le_bytes());
    wav.extend_from_slice(&4u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_size.to_le_bytes());
    wav.resize(44 + data_size as usize, 0);
    wav
}

/// The silent audio file a fixture write stores for each track.
pub(super) struct Silence {
    path: PathBuf,
    probe: bae_audio::ProbeResult,
    format: bae_types::audio_format::AudioFormat,
}

impl LibraryManager {
    /// Write the silent audio file in a folder of the system's temporary
    /// folder that no other write uses, and read what it holds.
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: a debug UI test's fixture files, which no library holds"
    )]
    pub(super) async fn write_silence(&self) -> Result<Silence, LibraryFixtureError> {
        let invalid = |detail: String| {
            LibraryFixtureError::Invalid(format!("the fixture's silent audio file: {detail}"))
        };
        let folder = std::env::temp_dir().join(format!("bae-fixture-{}", self.ids.new_id()));
        let path = folder.join("silence.wav");
        let target = path.clone();
        self.diagnostics
            .blocking("write a fixture's silent audio", move || {
                std::fs::create_dir_all(target.parent().expect("the file is in a folder"))
                    .and_then(|()| std::fs::write(&target, silent_wav(1)))
            })
            .await
            .map_err(|task| invalid(task.to_string()))?
            .map_err(|error| invalid(error.to_string()))?;
        let lease = bae_store::lease_one(&self.files).await;
        let probe = playing::probe_file(&path, lease.place().await)
            .map_err(|error| invalid(error.to_string()))?;
        let format =
            probe.playable_format().ok_or_else(|| invalid("is no audio bae plays".into()))?;
        Ok(Silence { path, probe, format })
    }

    /// The tracks of `album` on the release `seeded`, each playing the silent
    /// audio whole, as the rows of its audio.
    pub(super) async fn silent_tracks(
        &self,
        silence: &Silence,
        titles: &[String],
        seeded: &mut SeededAlbum,
        added: time::UtcDateTime,
    ) -> Result<(), LibraryFixtureError> {
        if titles.is_empty() {
            return Ok(());
        }
        let invalid = |detail: &str| {
            LibraryFixtureError::Invalid(format!("the fixture's silent audio file: {detail}"))
        };
        let duration_ms = u64::try_from(silence.probe.duration.as_millis())
            .map_err(|error| invalid(&error.to_string()))?;
        let lease = bae_store::lease_one(&self.files).await;
        let mut audio = SeededAudio {
            files: Vec::with_capacity(titles.len()),
            audio_formats: Vec::with_capacity(titles.len()),
            audio_segments: Vec::with_capacity(titles.len()),
        };
        for (index, title) in titles.iter().enumerate() {
            let number = u32::try_from(index + 1)
                .ok()
                .and_then(std::num::NonZeroU32::new)
                .ok_or_else(|| invalid("is past the last track number"))?;
            let track = DbTrack {
                id: self.ids.new_id().to_string(),
                release_id: seeded.release.id.clone(),
                title: title.clone(),
                medium_id: seeded.medium.id.clone(),
                side: std::num::NonZeroU8::MIN,
                track_number: number,
                duration_ms,
                stated_length_ms: None,
                created_at: added,
            };
            let StoredTrackFile { file, attachment, audio_format, segment } = self
                .store_track_file(
                    &lease,
                    &silence.path,
                    &seeded.release.id,
                    &track.id,
                    &silence.probe,
                    &silence.format,
                    &format!("track-{}.wav", number.get()),
                    added,
                )
                .await
                .map_err(|detail| invalid(&detail))?;
            audio.files.push((file, attachment));
            audio.audio_formats.push(audio_format);
            audio.audio_segments.push(segment);
            seeded.tracks.push(track);
        }
        seeded.audio = Some(audio);
        Ok(())
    }
}
