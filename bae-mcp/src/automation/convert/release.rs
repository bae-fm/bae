//! A library release as the automation surface shows it, from what records
//! state of it.

use super::*;
use bae_records::{CoverSource, DbFile, DbReleaseDetail, DbTrackGroup, DbTrackWithPeople};

/// The release `detail` with its tracks `groups` and the storage `actions` it
/// offers.
pub(crate) fn automation_release(
    detail: DbReleaseDetail,
    groups: Vec<DbTrackGroup>,
    actions: bae_transfers::DbStorageActions,
) -> AutomationRelease {
    let DbReleaseDetail {
        release,
        total_duration_ms,
        files,
        records,
        pinned,
        remote,
        upload,
        cover,
        release_number,
    } = detail;
    let cover_ref = bae_records::cover_ref(&release.id, cover.as_ref().map(|c| c.version.clone()));
    let source = cover.as_ref().map(|cover| &cover.source);
    let own_entry = matches!(source, Some(CoverSource::Original | CoverSource::Embedded { .. }));
    let mut gallery = Vec::new();
    let cover_file = match (&cover_ref, source) {
        (Some(cover_ref), _) if own_entry => {
            gallery.push(AutomationGalleryItem {
                id: "cover".to_string(),
                label: AutomationGalleryLabel::Cover,
                source: AutomationGallerySource::Cover {
                    image: AutomationImageRef::from_core(cover_ref.clone()),
                },
            });
            None
        }
        (_, Some(CoverSource::ReleaseFile { file_id })) => {
            gallery.push(AutomationGalleryItem {
                id: file_id.clone(),
                label: AutomationGalleryLabel::Cover,
                source: AutomationGallerySource::ReleaseFile { file_id: file_id.clone() },
            });
            Some(file_id.clone())
        }
        _ => None,
    };
    for image in files.images.iter().filter(|image| cover_file.as_ref() != Some(&image.id)) {
        gallery.push(AutomationGalleryItem {
            id: image.id.clone(),
            label: AutomationGalleryLabel::File { name: image.original_filename.clone() },
            source: AutomationGallerySource::ReleaseFile { file_id: image.id.clone() },
        });
    }
    let name = match release.release_name.as_deref() {
        Some(name) => AutomationReleaseName::Named { name: name.to_string() },
        None if release.pressing.typed.year.is_some()
            || !release.pressing.facts.media.is_empty() =>
        {
            AutomationReleaseName::Described {
                year: release.pressing.typed.year,
                media: release.pressing.facts.media.clone(),
            }
        }
        None => AutomationReleaseName::Numbered { number: release_number },
    };
    let summary = AutomationReleaseSummary {
        id: release.id.clone(),
        album_id: release.album_id.clone(),
        media: release.pressing.facts.media.clone(),
        storage_state: if remote {
            AutomationReleaseStorageState::InStorage { pinned }
        } else {
            AutomationReleaseStorageState::OnOneDevice
        },
        storage_actions: actions
            .offered
            .list()
            .into_iter()
            .map(AutomationReleaseStorageAction::from_core)
            .collect(),
        upload: upload.as_ref().map(|upload| {
            let progress = bae_records::UploadProgress::of_release(upload);
            AutomationReleaseUpload { queued: progress.queued, uploading: progress.uploading }
        }),
        transitioning: actions.transitioning,
        file_count: files.count,
        total_size: files.total_size,
        cover: cover_ref.map(AutomationImageRef::from_core),
    };
    let track_groups: Vec<AutomationTrackGroup> = groups
        .into_iter()
        .map(|group| AutomationTrackGroup {
            side: AutomationTrackSide::from_core(group.side),
            tracks: group.tracks.into_iter().map(automation_track).collect(),
        })
        .collect();
    let tracks = track_groups.iter().flat_map(|group| group.tracks.iter().cloned()).collect();
    AutomationRelease {
        summary,
        name,
        year: release.pressing.typed.year,
        labels: release.pressing.typed.labels,
        facts: release.pressing.facts,
        total_duration_ms,
        tracks,
        track_groups,
        files: files.files.into_iter().map(automation_file).collect(),
        image_files: files.images.into_iter().map(automation_file).collect(),
        gallery_items: gallery,
        records: records.into_iter().map(AutomationReleaseRecord::from_core).collect(),
    }
}

/// A track as the automation surface shows it, its artists the plain text of
/// the credits it shows.
fn automation_track(track: DbTrackWithPeople) -> AutomationTrackDetail {
    AutomationTrackDetail {
        person_names: bae_records::credits::library_line(&track.shown_people).plain_text(),
        position_text: track.position.text(),
        position: AutomationTrackPosition::from_core(track.position),
        id: track.id,
        title: track.title,
        duration_ms: track.duration_ms,
    }
}

/// A release file as the automation surface shows it, with the audio format
/// the scan read off it.
fn automation_file(file: DbFile) -> AutomationFileDetail {
    AutomationFileDetail {
        is_image: file.content_type.is_image(),
        content_type: file.content_type.to_string(),
        audio_format: file
            .source_audio
            .map(|source_audio| AutomationAudioFormat::from_core(source_audio.format)),
        id: file.id,
        original_filename: file.original_filename,
        file_size: file.file_size,
    }
}
