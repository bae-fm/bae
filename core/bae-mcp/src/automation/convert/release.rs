//! A library release as the automation surface shows it, from what records
//! state of it.

use super::*;
use bae_records::{DbFile, DbReleaseDetail, DbTrackGroup, DbTrackWithPeople};

/// The release `detail` with its tracks `groups`, the storage `actions` it
/// offers and its failed move to the cloud.
pub(crate) fn automation_release(
    detail: DbReleaseDetail,
    groups: Vec<DbTrackGroup>,
    actions: bae_transfers::DbStorageActions,
    move_failure: Option<AutomationMoveFailure>,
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
    let gallery = bae_records::release_gallery(
        cover_ref.as_ref(),
        cover.as_ref().map(|cover| &cover.source),
        files.images.iter().map(|image| (image.id.as_str(), image.original_filename.as_str())),
    );
    let name = AutomationReleaseName::from_core(bae_records::ReleaseName::of(
        release.release_name.as_deref(),
        release.pressing.typed.year,
        &release.pressing.facts.media,
        release_number,
    ));
    let summary = AutomationReleaseSummary {
        id: release.id.clone(),
        album_id: release.album_id.clone(),
        media: release.pressing.facts.media.clone(),
        storage_state: AutomationReleaseStorageState::from_core(bae_records::storage_state(
            remote, pinned,
        )),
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
        move_failure,
        file_count: files.count,
        total_size: files.total_size,
        cover: cover_ref.map(AutomationImageRef::from_core),
    };
    let track_groups: Vec<AutomationTrackGroup> = groups
        .into_iter()
        .map(|group| AutomationTrackGroup {
            side: AutomationTrackSide::from_core(group.side()),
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
        gallery_items: gallery.into_iter().map(AutomationGalleryItem::from_core).collect(),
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
