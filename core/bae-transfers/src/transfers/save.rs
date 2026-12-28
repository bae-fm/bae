//! The save arm: rendered standalone output files — decode then encode to the
//! preset codec, tags from bae's metadata, optional embedded cover, and a
//! token-pattern filename. The output queue/staging/marker/replace live in
//! [`super::output`]; the verbatim export arm in [`super::export`].

use super::output::output_percent;
use super::*;
use bae_records::TrackForSave;
use bae_track_audio::track_sources::SourceStream;
use bae_track_audio::{SegmentDecodeParams, StreamDecodeParams};
use bae_types::resolved_track_audio::ResolvedTrackAudio;
use bae_util::running_shares::SharesWatch;
use std::collections::HashMap;
use std::num::NonZeroUsize;
use std::sync::Arc;

/// Tag fields to embed on an exported track file.
pub(crate) struct SaveTags {
    pub title: String,
    /// The track's credits: its own, else the album's. Each is its own
    /// ARTIST value in the file, joined by nothing.
    pub artists: bae_types::credits::CreditLine,
    /// The album's credits, each its own ALBUMARTIST value.
    pub album_artists: bae_types::credits::CreditLine,
    pub album: String,
    /// The year the album first came out.
    pub album_year: Option<i32>,
    /// The year this release came out, else the album's: the file's YEAR.
    pub year: Option<i32>,
    /// The track's medium among its release's, for a release of several
    /// mediums. `None` for a release of one, which writes no disc tag.
    pub disc: Option<u32>,
}

/// Tag data resolved for one track — everything a filename template or the
/// tag writer needs, before applying the user's metadata selection. Resolved
/// from the database alone: no audio or cover read, so the filename-suggestion
/// path can build it without touching a whole file or the cloud.
pub(crate) struct ResolvedSaveTags {
    pub tags: SaveTags,
    /// The track's number on its side.
    pub track_number: u32,
    pub total_tracks: usize,
}

impl ResolvedSaveTags {
    /// The tags a saved copy of a track carries, from what the library
    /// stores of it.
    pub(crate) fn of(tags: bae_records::DbTrackTags) -> Self {
        Self {
            tags: SaveTags {
                title: tags.title,
                artists: bae_records::credits::library_line(&tags.artists),
                album_artists: bae_records::credits::library_line(&tags.album_people),
                album: tags.album_title,
                album_year: tags.album_year,
                year: bae_records::shown_year(tags.release_year, tags.album_year),
                disc: tags.disc,
            },
            track_number: tags.number,
            total_tracks: tags.total_tracks,
        }
    }
}

/// The credits a saved copy of a track writes: its ARTIST values, then its
/// ALBUMARTIST values.
#[cfg(any(test, feature = "test-utils"))]
pub fn saved_credits(
    tags: bae_records::DbTrackTags,
) -> (bae_types::credits::CreditLine, bae_types::credits::CreditLine) {
    let tags = ResolvedSaveTags::of(tags).tags;
    (tags.artists, tags.album_artists)
}

/// One track of a save: its tags, its stored audio, and which of its audio
/// the saved file carries. Holds no open source; a save opens the files a
/// plan reads only while that track is being saved.
pub(crate) struct SaveTrackPlan {
    pub(super) resolved: ResolvedSaveTags,
    pub(super) audio: ResolvedTrackAudio,
    window: SaveWindow,
    /// The ReplayGain tags the saved file carries; `None` when the save
    /// writes no loudness tags.
    pub(super) replay_gain: Option<super::save_encoder::ReplayGainTags>,
}

/// The save preset of `saving` that `preset_id` names.
pub(super) fn preset_named(
    saving: &bae_preferences::SaveSettings,
    preset_id: &str,
) -> Result<bae_preferences::SavePreset, TransferError> {
    saving
        .presets
        .iter()
        .find(|preset| preset.id == preset_id)
        .cloned()
        .ok_or_else(|| TransferError::Save(format!("save preset {preset_id} does not exist")))
}

impl Transfers {
    /// One track's save plan under `window`: its tags and stored audio as
    /// the library's read gave them. No source is opened here; the save opens
    /// the files the plan reads while it saves that track.
    fn save_track_plan(
        track: TrackForSave,
        window: SaveWindow,
        loudness_tags: bool,
    ) -> SaveTrackPlan {
        let replay_gain =
            loudness_tags.then(|| super::save_encoder::ReplayGainTags::of(&track.audio));
        SaveTrackPlan {
            resolved: ResolvedSaveTags::of(track.tags),
            audio: track.audio,
            window,
            replay_gain,
        }
    }

    /// The cover bytes a save of `release_id` embeds: the art of the release
    /// the tracks are on, the same rule playback applies. `None` when the
    /// preset does not embed — the file is then never read — or the release
    /// has no art.
    pub async fn save_cover_image(
        &self,
        release_id: &str,
        embed_cover: bool,
    ) -> Result<Option<Vec<u8>>, TransferError> {
        if !embed_cover {
            return Ok(None);
        }
        Ok(self.records.read_cover_copy(release_id, CoverCopy::Large, &self.files).await?)
    }

    /// Open a streaming read of one release file for the save decoder: a
    /// sparse buffer sized to the stored file size, filled on demand through
    /// coven's locality-aware ranged read (the user's own file, the local
    /// store, the cache, or the cloud with decrypt). A read failure — or a
    /// file shorter than the stored size — fails the buffer, and the decode
    /// fails loudly with that read's error.
    fn open_save_source(
        &self,
        (file, size): (coven::FileId, u64),
        lease: &coven::FileLease,
    ) -> SourceStream {
        SourceStream::of_release_file(
            std::sync::Arc::new(self.records.clone()),
            file,
            size,
            self.diagnostics.clone(),
            lease.clone(),
            "save",
        )
    }

    /// The coven file and size of every release file `plans` read, by the
    /// release file's id, for opening them as the save reaches the tracks
    /// reading them.
    fn save_sources<'a>(
        plans: impl IntoIterator<Item = &'a SaveTrackPlan>,
    ) -> HashMap<String, (coven::FileId, u64)> {
        plans
            .into_iter()
            .flat_map(|plan| {
                plan.audio
                    .segments
                    .iter()
                    .chain(plan.window.next.iter().flat_map(|next| next.segments.iter()))
            })
            .map(|segment| (segment.file_id.clone(), (segment.file, segment.file_size)))
            .collect()
    }

    /// The default filename (stem, no extension) a single-track "Save as…"
    /// suggests for `track_id`, rendered from the library's one filename
    /// pattern and the track's tag data, and written as a release save writes
    /// it (`save_file_name`). The name is the same in every format. Reads no
    /// audio and no cover — only the database — so seeding a save panel never
    /// touches a whole file or the cloud.
    pub async fn save_track_suggested_name(&self, track_id: &str) -> Result<String, TransferError> {
        let pattern = bae_preferences::save_settings(&self.store).await?.filename_pattern;
        let resolved = ResolvedSaveTags::of(self.records.track_tags(track_id).await?);
        let stem = super::save_encoder::render_save_filename(&pattern, &resolved)
            .map_err(TransferError::FilenamePattern)?;
        // coven's name for a file depends on its extension only when a name
        // is cut to fit; `flac` and `aiff` are the longest, so the stem fits
        // under every format's extension.
        let name = super::save_encoder::save_file_name(&stem, "flac");
        Ok(name
            .to_str()
            .and_then(|name| name.strip_suffix(".flac"))
            .expect("coven writes a name made of text as text, keeping its extension")
            .to_string())
    }

    /// How far each running save of one track has got, by the track's id, now
    /// and as it moves. A save has a share from its start to its end.
    pub fn watch_track_saves(&self) -> SharesWatch<String> {
        self.track_saves.watch()
    }

    /// Save one track to `output_path` under the preset named by `preset_id`
    /// (must exist). The source audio is decoded and re-encoded to the
    /// preset's codec, or copied when the track is already in it; either way
    /// the file is tagged from bae's metadata and has the cover art embedded.
    pub async fn save_track(
        &self,
        track_id: &str,
        output_path: &Path,
        preset_id: &str,
    ) -> Result<(), TransferError> {
        let run = self.track_saves.run(track_id.to_string());
        run.reached(0.0);
        let saving = bae_preferences::save_settings(&self.store).await?;
        let preset = preset_named(&saving, preset_id)?;
        self.preferences.set_last_save_preset(preset.clone()).await?;
        let read = self.records.track_for_save(track_id).await?;
        let extras = bae_preferences::preferences(&self.store).await?.save_extras;
        let cover = self.save_cover_image(&read.track.audio.release_id, extras.embed_cover).await?;
        let plan = Self::save_track_plan(
            read.track,
            SaveWindow { next: read.next, is_first_track: read.is_first },
            extras.loudness_tags,
        );
        let sources = Self::save_sources([&plan]);
        super::save_encoder::SaveService::save_tracks(
            vec![(plan, output_path.to_path_buf())],
            cover,
            preset.codec,
            &self.files,
            NonZeroUsize::MIN,
            super::save_encoder::ExistingOutput::Replace,
            |file_id: &String, lease: &coven::FileLease| {
                self.open_save_source(sources[file_id], lease)
            },
            Arc::new(|| {}),
            Arc::new(move |share| run.reached(share)),
            self.diagnostics.bug_sink(),
        )
        .await
        .map_err(|error| save_failed(&self.diagnostics, error))
    }

    /// Save the release `release_id` into `staging_dir` under `preset`, each
    /// file named by `filename_pattern`.
    pub(super) async fn save_release_tracks_to_dir(
        &self,
        release_id: &str,
        preset: bae_preferences::SavePreset,
        filename_pattern: &bae_preferences::SaveFilenamePattern,
        extras: bae_preferences::SaveExtras,
        staging_dir: &std::path::Path,
    ) -> Result<(), TransferError> {
        let tracks = self.records.release_tracks_for_save(release_id).await?;
        let total = tracks.len();
        let cover = self.save_cover_image(release_id, extras.embed_cover).await?;
        // Each track's plan carries the track after it, whose gap goes at the
        // end of this one's file.
        let nexts: Vec<Option<ResolvedTrackAudio>> = tracks
            .iter()
            .skip(1)
            .map(|track| Some(track.audio.clone()))
            .chain(std::iter::once(None))
            .collect();
        let mut used_paths = std::collections::HashSet::new();
        let mut saves = Vec::with_capacity(total);
        for (index, (track, next)) in tracks.into_iter().zip(nexts).enumerate() {
            let plan = Self::save_track_plan(
                track,
                SaveWindow { next, is_first_track: index == 0 },
                extras.loudness_tags,
            );
            let stem = super::save_encoder::render_save_filename(filename_pattern, &plan.resolved)
                .map_err(TransferError::FilenamePattern)?;
            let output_path =
                unique_output_path(staging_dir, &stem, preset.codec.extension(), &mut used_paths);
            saves.push((plan, output_path));
        }

        let sources = Self::save_sources(saves.iter().map(|(plan, _)| plan));
        let saved = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let on_saved = {
            let owner = self.clone();
            let release_id = release_id.to_string();
            Arc::new(move || {
                let saved = saved.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
                owner.set_output_progress(&release_id, output_percent(saved, total));
            })
        };
        // Decoding and encoding are CPU work: save as many tracks at once as
        // there are cores, which also bounds the source files open at once.
        let parallelism = std::thread::available_parallelism().unwrap_or_else(|error| {
            tracing::warn!(
                "could not read the available parallelism ({error}); saving one track at a time"
            );
            NonZeroUsize::MIN
        });
        super::save_encoder::SaveService::save_tracks(
            saves,
            cover,
            preset.codec,
            &self.files,
            parallelism,
            super::save_encoder::ExistingOutput::Refuse,
            |file_id: &String, lease: &coven::FileLease| {
                self.open_save_source(sources[file_id], lease)
            },
            on_saved,
            // A release's save shows its progress by the tracks saved.
            Arc::new(|_| {}),
            self.diagnostics.bug_sink(),
        )
        .await
        .map_err(|error| save_failed(&self.diagnostics, error))
    }
}

/// A save's failure as the library reports it: a save that could not be
/// written fails as a save, and work in it that panicked is reported as a bug.
pub(super) fn save_failed(
    diagnostics: &bae_diagnostics::Diagnostics,
    error: super::save_encoder::SaveError,
) -> TransferError {
    match error {
        super::save_encoder::SaveError::Failed(detail) => TransferError::Save(detail),
        super::save_encoder::SaveError::Io(error) => TransferError::SaveIo(error),
        super::save_encoder::SaveError::Unfinished(failed) => diagnostics.bug(failed).into(),
    }
}

/// Which of a track's stored audio its saved file carries. Every save writes
/// one file per track by one rule: the track's gap goes at the end of the
/// track before it (the `next` track's pregap segments appended here, with its
/// generated pregap as trailing silence), and the hidden audio before track 1
/// stays at the start of track 1.
struct SaveWindow {
    next: Option<ResolvedTrackAudio>,
    is_first_track: bool,
}

/// The segments a saved track file decodes, in order, and the silence around
/// them.
struct SaveSegments<'a> {
    segments: Vec<&'a bae_types::resolved_track_audio::ResolvedTrackAudioSegment>,
    leading_silence_frames: u64,
    trailing_silence_frames: u64,
}

impl SaveTrackPlan {
    fn segments(&self) -> SaveSegments<'_> {
        let audio = &self.audio;
        let SaveWindow { next, is_first_track } = &self.window;

        let own_audio_pregap = pregap_frames(audio.pregap_samples);
        let include_own_pregap = *is_first_track || own_audio_pregap == 0;
        let mut segments: Vec<_> = audio
            .segments
            .iter()
            .filter(|segment| {
                include_own_pregap
                    || segment.role == bae_types::track_audio::DbAudioSegmentRole::Main
            })
            .collect();
        let leading_silence_frames =
            if *is_first_track { pregap_frames(audio.generated_pregap_samples) } else { 0 };
        let mut trailing_silence_frames = 0;
        if let Some(next) = next {
            if pregap_frames(next.pregap_samples) > 0 {
                segments.extend(next.segments.iter().filter(|segment| {
                    segment.role == bae_types::track_audio::DbAudioSegmentRole::AudioPregap
                }));
            }
            trailing_silence_frames = pregap_frames(next.generated_pregap_samples);
        }
        SaveSegments { segments, leading_silence_frames, trailing_silence_frames }
    }

    /// The frames the saved file has: its silences and each segment's stretch
    /// of its file. A segment that runs to its file's end states no end, so
    /// it counts the track's length, which is that stretch's.
    pub(crate) fn frames(&self) -> u64 {
        let window = self.segments();
        let sample_rate = u64::from(self.audio.sample_rate.get());
        let decoded: u64 = window
            .segments
            .iter()
            .map(|segment| match segment.span.end_sample {
                Some(end) => end - segment.span.start_sample,
                None => self.audio.duration_ms * sample_rate / 1000,
            })
            .sum();
        window.leading_silence_frames + decoded + window.trailing_silence_frames
    }

    /// The segment whose file's bytes are already what `codec` writes for this
    /// track, which a save copies instead of decoding and encoding it: the
    /// track is all of one file, at the depth the codec writes, in the codec's
    /// own container. Only lossless codecs qualify, since a lossy one writes
    /// the bitrate the format names, which the stored file does not state. A
    /// track cut from an image, or given a gap or hidden audio from the track
    /// after or before it, is not one file's bytes.
    pub(crate) fn copied_file(
        &self,
        codec: &bae_preferences::SaveCodec,
    ) -> Option<&bae_types::resolved_track_audio::ResolvedTrackAudioSegment> {
        use bae_preferences::SaveCodec;
        use bae_util::audio_container::AudioContainer;
        use bae_util::content_type::ContentType;

        let window = self.segments();
        let [segment] = window.segments[..] else {
            return None;
        };
        if window.leading_silence_frames != 0
            || window.trailing_silence_frames != 0
            || segment.span != bae_types::track_audio::SegmentSpan::whole_file()
        {
            return None;
        }
        let container = &segment.container;
        let audio = &self.audio;
        let depth = audio.bits_per_sample;
        // What the file states of PCM does not say whether its samples are
        // signed integers, which float, unsigned and companded PCM share the
        // type with; WAV and AIFF files at 16 or 24 bits always are.
        let integer_pcm = audio.content_type == ContentType::Pcm
            && matches!(depth.map(std::num::NonZeroU32::get), Some(16 | 24));
        let already = match codec {
            SaveCodec::Flac { bit_depth } => {
                *container == AudioContainer::Flac
                    && audio.content_type == ContentType::Flac
                    && depth.is_some_and(|depth| bit_depth.bits(Some(depth)) == depth.get())
            }
            SaveCodec::Wav { bit_depth } => {
                *container == AudioContainer::Wav
                    && integer_pcm
                    && depth.is_some_and(|depth| bit_depth.bits(Some(depth)) == depth.get())
            }
            SaveCodec::Aiff { bit_depth } => {
                *container == AudioContainer::Aiff
                    && integer_pcm
                    && depth.is_some_and(|depth| bit_depth.bits(Some(depth)) == depth.get())
            }
            SaveCodec::Mp3 { .. } | SaveCodec::Aac { .. } | SaveCodec::OpusOgg { .. } => false,
        };
        already.then_some(segment)
    }

    /// The release files this track's saved audio reads, by id.
    pub(crate) fn source_files(&self) -> Vec<String> {
        self.segments().segments.iter().map(|segment| segment.file_id.clone()).collect()
    }

    /// The decode of this track's saved audio from its files' open `streams`.
    pub(crate) fn decode(
        &self,
        streams: &HashMap<String, bae_audio::sparse_buffer::SharedSparseBuffer>,
    ) -> Result<StreamDecodeParams, TransferError> {
        let window = self.segments();
        let segments = window
            .segments
            .iter()
            .map(|segment| {
                let stream = streams.get(&segment.file_id).ok_or_else(|| {
                    TransferError::Save(format!(
                        "no audio stream opened for file {}",
                        segment.file_id
                    ))
                })?;
                Ok(SegmentDecodeParams::new(stream.clone(), segment.span, 0))
            })
            .collect::<Result<Vec<_>, TransferError>>()?;
        Ok(StreamDecodeParams::new(
            segments,
            byte_seekable(&self.audio),
            window.leading_silence_frames,
            window.trailing_silence_frames,
        ))
    }
}

/// Whether this track's codec keeps its place on a by-byte jump to a recorded
/// landing, as playback decides it.
fn byte_seekable(audio: &ResolvedTrackAudio) -> bool {
    bae_audio::byte_jump_keeps_place(&audio.content_type)
}

/// A format with no recorded pregap has none.
fn pregap_frames(samples: Option<u64>) -> u64 {
    samples.unwrap_or(0)
}

#[cfg(desktop)]
fn unique_output_path(
    dir: &std::path::Path,
    stem: &str,
    extension: &str,
    used_paths: &mut std::collections::HashSet<std::path::PathBuf>,
) -> std::path::PathBuf {
    let mut index = 1usize;
    loop {
        let candidate_stem =
            if index == 1 { stem.to_string() } else { format!("{stem} ({index})") };
        let path = dir.join(super::save_encoder::save_file_name(&candidate_stem, extension));
        if used_paths.insert(path.clone()) {
            return path;
        }
        index += 1;
    }
}

#[cfg(test)]
#[path = "save_tests.rs"]
mod tests;
