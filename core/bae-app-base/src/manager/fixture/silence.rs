//! The audio of a fixture album's tracks: each track plays silent
//! CD audio (16-bit, 44.1 kHz, two channels), stored as an import stores a
//! folder of track files, so every screen the core serves for an imported
//! album, the release editor among them, works on a fixture album.

use super::*;
use bae_records::SeededAudio;

use track_file::TrackFile;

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

#[cfg(test)]
impl Silence {
    /// The silent audio file.
    pub(super) fn path(&self) -> &std::path::Path {
        &self.path
    }
}

impl LibraryManager {
    /// Write `seconds` of silent audio to a file in a folder of the app directory's
    /// fixture files that no other write uses, and read what it holds.
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: a debug UI test's fixture files, which no library holds"
    )]
    pub(super) async fn write_silence(&self, seconds: u32) -> Result<Silence, LibraryFixtureError> {
        let invalid = |detail: String| {
            LibraryFixtureError::Invalid(format!("the fixture's silent audio file: {detail}"))
        };
        let folder = self.app_dir.fixture_files().join(self.ids.new_id().to_string());
        let path = folder.join("silence.wav");
        let target = path.clone();
        self.diagnostics
            .blocking("write a fixture's silent audio", move || {
                std::fs::create_dir_all(target.parent().expect("the file is in a folder"))
                    .and_then(|()| std::fs::write(&target, silent_wav(seconds)))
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

    /// The tracks titled `discs` on the release `seeded`, each disc's on the
    /// medium at the same place, each track playing the silent audio whole,
    /// as the rows of its audio.
    pub(super) async fn silent_tracks(
        &self,
        silence: &Silence,
        discs: &[&[String]],
        seeded: &mut SeededRelease,
        added: time::UtcDateTime,
    ) -> Result<(), LibraryFixtureError> {
        let count: usize = discs.iter().map(|titles| titles.len()).sum();
        if count == 0 {
            return Ok(());
        }
        let invalid = |detail: &str| {
            LibraryFixtureError::Invalid(format!("the fixture's silent audio file: {detail}"))
        };
        let lease = bae_store::lease_one(&self.files).await;
        let mut audio = SeededAudio {
            files: Vec::with_capacity(count),
            audio_formats: Vec::with_capacity(count),
            audio_segments: Vec::with_capacity(count),
        };
        for (disc, titles) in discs.iter().enumerate() {
            for (index, title) in titles.iter().enumerate() {
                // Each track has a file of its own, numbered across the
                // release.
                let file_name = format!("track-{}.wav", seeded.tracks.len() + 1);
                let source = TrackFile {
                    title,
                    path: &silence.path,
                    file_name: &file_name,
                    probe: &silence.probe,
                    format: &silence.format,
                };
                self.lay_track_file(&lease, seeded, &mut audio, disc, index, &source, added)
                    .await
                    .map_err(|detail| invalid(&detail))?;
            }
        }
        seeded.audio = Some(audio);
        Ok(())
    }
}
