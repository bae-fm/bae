//! A playing album laid out over a CUE image, as an import lays out an
//! image's tracks. Only a desktop reads a sheet: the import's sheet reading
//! and audio-format build are the desktop's.

use super::*;
use bae_import::{CueAnalyzedAudioFile, CueFlacAnalysis, TrackAudio, TrackFile};
use bae_records::{NewReleaseFile, SeededAudio};
use std::sync::Arc;

impl LibraryManager {
    /// `playing` as the album its write inserts, its tracks laid over the
    /// audio `cue_sheet` carves, added at `added`, and the id of the track
    /// playback is on.
    pub(super) async fn seeded_cue_album(
        &self,
        playing: &FixturePlaying,
        cue_sheet: &std::path::Path,
        added: time::UtcDateTime,
        artists: &mut Vec<DbPerson>,
    ) -> Result<(SeededAlbum, String), LibraryFixtureError> {
        let invalid = |detail: String| {
            LibraryFixtureError::Invalid(format!(
                "the playing album's sheet {}: {detail}",
                cue_sheet.display()
            ))
        };
        // The fixture reads its files one at a time in one place, and drops
        // the lease before build_audio_formats takes its own.
        let lease = bae_store::lease_one(&self.files).await;
        let sheet = bae_import::cue_sheet::parse_cue_sheet(cue_sheet, lease.place().await)
            .map_err(|error| invalid(error.to_string()))?;
        let folder = cue_sheet.parent().ok_or_else(|| invalid("names no folder".to_string()))?;
        // Each file the sheet names, probed, with what the scan reads of it.
        let mut audio_files: Vec<CueAnalyzedAudioFile> = Vec::new();
        let mut scanned_audio = Vec::new();
        for track in sheet.playable_tracks() {
            if audio_files.iter().any(|file| file.file_reference == track.file_reference) {
                continue;
            }
            let path = folder.join(&track.file_reference);
            let unplayable = || invalid(format!("{} is no audio bae plays", path.display()));
            let probe = probe_file(&path, lease.place().await).map_err(|error| {
                invalid(format!("{} is no audio bae plays: {error}", path.display()))
            })?;
            scanned_audio
                .push(bae_import::folder_scanner::scanned_audio(&probe).ok_or_else(unplayable)?);
            audio_files.push(CueAnalyzedAudioFile {
                file_reference: track.file_reference.clone(),
                path,
                probe,
            });
        }
        let sheet_id = cue_sheet
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| invalid("names no file".to_string()))?
            .to_string();
        let analysis = Arc::new(CueFlacAnalysis { sheet_id, cue_sheet: sheet, audio_files });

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
        let release_id = release.release.id.clone();
        let sheet_name = cue_sheet.to_string_lossy();
        let mut tracks_to_files = Vec::new();
        let mut current = None;
        for (index, track) in analysis.cue_sheet.playable_tracks().enumerate() {
            let title = track
                .title
                .clone()
                .ok_or_else(|| invalid(format!("track {} has no TITLE", track.number)))?;
            let duration_ms =
                bae_import::probe::sheet_track_duration_ms(&analysis, index, &sheet_name)
                    .map_err(|error| invalid(error.to_string()))?;
            let db_track = DbTrack {
                id: self.ids.new_id().to_string(),
                release_id: release_id.clone(),
                title,
                // The image is the album's one disc.
                medium_id: release.mediums[0].id.clone(),
                side: std::num::NonZeroU8::MIN,
                track_number: std::num::NonZeroU32::new(track.number)
                    .ok_or_else(|| invalid(format!("track {} has no number", track.number)))?,
                duration_ms,
                stated_length_ms: None,
                created_at: added,
            };
            if track.number == playing.track {
                current = Some(db_track.id.clone());
            }
            tracks_to_files.push(TrackFile {
                db_track,
                audio: TrackAudio::CueBacked { cue_pair: analysis.clone(), cue_index: index },
            });
        }
        let current =
            current.ok_or_else(|| invalid(format!("holds no track {}", playing.track)))?;

        let mut files = Vec::new();
        let mut file_ids = std::collections::HashMap::new();
        for (audio, scanned) in analysis.audio_files.iter().zip(scanned_audio) {
            let mut file = NewReleaseFile::new(
                &release_id,
                &audio.file_reference,
                audio.probe.content_type.clone(),
                bae_records::ReleaseFileRole::Audio,
                self.ids.new_id().to_string(),
                added,
            );
            // What the scan read of it, as an import records it.
            file.source_audio = Some(bae_records::source_audio::SourceAudioFile {
                layout: Some(bae_records::source_audio::SourceAudioLayout::Cue),
                format: scanned.format,
                content_type: scanned.content_type,
                container: scanned.container,
                duration_ms: scanned.duration_ms,
            });
            let attachment = coven::prepare_user_file(&audio.path, &lease, |_| {})
                .await
                .map_err(|error| invalid(format!("{}: {error}", audio.path.display())))?;
            file_ids.insert(audio.path.clone(), file.id.clone());
            files.push((file, attachment));
        }

        drop(lease);
        let built = {
            let clock = self.clock.clone();
            let budget = self.files.clone();
            let ids = self.ids.clone();
            let tracks = tracks_to_files.clone();
            self.diagnostics
                .blocking("build a fixture's audio formats", move || {
                    bae_import::service::build_audio_formats(
                        &tracks,
                        &file_ids,
                        clock.as_ref(),
                        ids.as_ref(),
                        &budget,
                    )
                })
                .await
                .map_err(|failed| invalid(failed.to_string()))?
                .map_err(|error| invalid(error.to_string()))?
        };
        release.tracks = tracks_to_files.into_iter().map(|track| track.db_track).collect();
        release.audio = Some(SeededAudio {
            files,
            audio_formats: built.audio_formats,
            audio_segments: built.audio_segments,
        });
        seeded.releases.push(release);
        Ok((seeded, current))
    }
}
