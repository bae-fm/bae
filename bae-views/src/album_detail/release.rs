//! Resolved release types (`ReleaseSummary`, `ReleaseDetail`) and the pure
//! projections that produce them from raw DB aggregates.

use super::*;
use crate::DbReleaseSummary;
use bae_records::DbReleaseDetail;

/// What release detail reads beside the release's rows: its cover and its
/// album's year and compilation flag.
#[derive(Debug, Clone)]
pub(crate) struct ReleaseResolveCtx {
    pub(crate) cover: Option<ImageRef>,
    /// Whether the owning album is a compilation. Decides `TrackDetail::display_artist`
    /// — the one album-level fact the per-track artist decision needs.
    pub(crate) is_compilation: bool,
    /// The owning album's year, which [`ReleaseDetail::distinct_year`] is read against.
    pub(crate) album_year: Option<i32>,
}

/// The release's year when it differs from its album's, else `None`: what a
/// line about the pressing names, since the album's year is already shown
/// above it.
pub(crate) fn distinct_year(year: Option<i32>, album_year: Option<i32>) -> Option<i32> {
    year.filter(|year| Some(*year) != album_year)
}

/// The slim projection a list view (Storage Manager, release pickers) renders one
/// row from. Every field is pre-computed; nothing downstream derives anything.
/// Composed into [`ReleaseDetail`] for detail views.
///
/// Invariant: `album_id` names an album that exists — enforced by the
/// `releases.album_id` FK and by `delete_release`, which removes the album when its
/// last release goes.
#[derive(Debug, Clone, PartialEq)]
pub struct ReleaseSummary {
    pub id: String,
    pub album_id: String,
    /// What the release is made of, each carrier with its count; empty if
    /// unknown.
    pub media: Vec<bae_types::pressing::MediaCount>,
    /// Where its files are, and whether this device keeps them offline.
    pub storage_state: ReleaseStorageState,
    /// The transitions available right now, decided in SQL from
    /// `storage_state`, whether this device holds the originals an upload reads,
    /// and whether the library syncs; empty without it, and while
    /// the release is `transitioning`. The UI renders these and never
    /// re-derives availability.
    pub storage_actions: Vec<ReleaseStorageAction>,
    /// What of the release waits in this device's upload queue; `None` when
    /// nothing does.
    pub upload: Option<ReleaseUpload>,
    /// Whether a transition is under way: files waiting to upload, or a
    /// transfer running. It offers only cancelling; another storage action
    /// would race it.
    pub transitioning: bool,
    pub file_count: i64,
    pub total_size: u64,
    /// This release's *own* cover, or `None` when it has no cover row. Keyed on the
    /// release id, so two releases of one album each resolve to their own art rather
    /// than to the album's primary cover.
    pub cover: Option<ImageRef>,
}

impl ReleaseSummary {
    /// Builds a release summary from its raw row. [`ReleaseDetail::from_raw`]
    /// calls it too.
    pub(crate) fn from_raw(raw: DbReleaseSummary, cover: Option<ImageRef>) -> ReleaseSummary {
        let storage_state = storage_state(raw.remote, raw.pinned);
        let upload = raw.upload.map(ReleaseUpload::from_raw);
        ReleaseSummary {
            id: raw.id,
            album_id: raw.album_id,
            media: raw.media,
            storage_state,
            storage_actions: raw.actions.offered.list(),
            upload,
            transitioning: raw.actions.transitioning,
            file_count: raw.file_count,
            total_size: raw.total_size,
            cover,
        }
    }
}

/// A release's files in this device's upload queue: how many wait and how
/// many are being sent now, and its summary of those and of its stored
/// files. How far and how fast the files being sent go is the release's
/// transfer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseUpload {
    pub progress: bae_records::UploadProgress,
    /// How many of the release's files are uploading, queued and stored,
    /// each left out at zero.
    pub summary: Vec<bae_transfers::TransferCount>,
    /// The name of the file whose missing original its move waits for,
    /// while none of its files is being sent.
    pub missing: Option<String>,
}

impl ReleaseUpload {
    pub(crate) fn from_raw(raw: bae_records::DbReleaseUpload) -> Self {
        let progress = bae_records::UploadProgress::of_release(&raw);
        use bae_transfers::TransferStage;
        Self {
            summary: bae_transfers::transfer_summary([
                ("core.queue.uploading", progress.uploading, TransferStage::Moving),
                ("core.queue.queued_to_upload", progress.queued, TransferStage::Waiting),
                ("core.queue.stored", raw.stored, TransferStage::Done),
            ]),
            progress,
            missing: raw.missing,
        }
    }
}

/// The fat projection for the album detail view: a [`ReleaseSummary`] plus what only
/// a detail view needs (tracks, files, gallery). Split this way so a list consumer
/// can render a row without loading tracks.
#[derive(Debug, Clone)]
pub struct ReleaseDetail {
    pub summary: ReleaseSummary,
    /// The stored `release_name`, else its year and media, else its position
    /// within its album. The resolver picks that position, so no consumer needs
    /// the index.
    pub name: ReleaseName,
    pub year: Option<i32>,
    /// The release's year when it differs from its album's, else `None`: what a
    /// line about the pressing names, since the album's year is already shown
    /// above it.
    pub distinct_year: Option<i32>,
    /// Every label the release is on, each with its catalog number.
    pub labels: Vec<bae_types::pressing::ReleaseLabel>,
    /// What the pressing is: its area, media, status, packaging and details.
    pub facts: bae_types::pressing::PressingFacts,
    /// Summed across all tracks, in milliseconds. The UI formats it.
    pub total_duration_ms: u64,
    pub tracks: Vec<TrackDetail>,
    pub track_groups: Vec<TrackGroup>,
    /// Who did what on the release and its tracks, every role: see
    /// [`CreditRow`].
    pub credits: Vec<CreditRow>,
    pub files: Vec<FileDetail>,
    /// The files no track plays from, in `files` order: the files the editor's
    /// Files section lists.
    pub other_files: Vec<FileDetail>,
    /// Whether any file is one no track plays from.
    pub has_other_files: bool,
    pub source_audio: Option<SourceAudioSummary>,
    /// The images bae can show: the gallery shows them, and no Files list
    /// holds them.
    pub image_files: Vec<FileDetail>,
    /// The cover, then every image file the release has — including cloud-only ones,
    /// which the lightbox fetches on demand.
    pub gallery_items: Vec<GalleryItem>,
    /// How many items `gallery_items` holds. A screen decides from this
    /// count whether the gallery opens and what total its page counter shows.
    pub gallery_item_count: u32,
    /// Whether this device can play the release now, and why not.
    pub playability: ReleasePlayability,
    /// Whether the release's page offers Play, Shuffle, Play next and Add to
    /// queue: exactly when this device can play it.
    pub offers_playback: bool,
    /// Whether the release's page shows a transfer row: while any of its files
    /// are in this device's upload queue, even when this device can't play it,
    /// and while its pin waits, runs or has failed.
    pub shows_transfer_lines: bool,
    /// The download control's state for the release, from its entry in the
    /// download queue as it was read; `None` when there is no control to show.
    pub download_status: Option<ReleaseDownloadStatus>,
    /// Where the release stands in being moved to this device, in the download queue;
    /// `None` when it is not being.
    pub move_to_this_device: Option<MoveToThisDeviceStatus>,
    /// Every catalog's description of this release, in the order surfaces list
    /// catalogs. Empty when no catalog describes it.
    pub records: Vec<bae_catalogs::records::ReleaseRecord>,
    /// Whether any catalog describes this release.
    pub has_records: bool,
}

impl ReleaseDetail {
    /// The index of the track [track_id] among the items of this release's
    /// track list, or `None` when the release holds no track by that id. The
    /// list has, for each group, a heading when the group's side has one, an
    /// item for each track, and the group's play time when it shows one.
    pub fn track_list_item(&self, track_id: &str) -> Option<u32> {
        let mut item = 0usize;
        for group in &self.track_groups {
            if !matches!(group.side, bae_types::mediums::TrackSide::Flat) {
                item += 1;
            }
            if let Some(place) = group.tracks.iter().position(|track| track.id == track_id) {
                let index = item + place;
                return Some(u32::try_from(index).expect("a release holds fewer than 2^32 items"));
            }
            item += group.tracks.len();
            if group.shows_time
                && bae_util::duration::DurationUnits::from_millis(group.total_duration_ms).is_some()
            {
                item += 1;
            }
        }
        None
    }

    /// Joins each track's shown artist names, projects each
    /// file's stored scan facts, groups tracks by side, builds the gallery, derives
    /// `name`, and composes the slim [`ReleaseSummary`].
    ///
    /// Both ordinary reads and subscriptions route through here, so the resolve
    /// logic stays in one place.
    pub(crate) fn from_raw(
        raw: DbReleaseDetail,
        download: Option<bae_transfers::DownloadEntry>,
        actions: crate::DbStorageActions,
        ctx: &ReleaseResolveCtx,
        tracks_rating_system: bae_people::people::RatingSystem,
    ) -> ReleaseDetail {
        let release = raw.release;

        let credits: Vec<CreditRow> = raw.credits.into_iter().map(CreditRow::from_raw).collect();
        let track_groups: Vec<TrackGroup> = raw
            .track_groups
            .into_iter()
            .map(|group| TrackGroup::from_raw(group, ctx.is_compilation, tracks_rating_system))
            .collect();
        let tracks: Vec<TrackDetail> =
            track_groups.iter().flat_map(|group| group.tracks.iter().cloned()).collect();

        let remote = raw.remote;
        let playability = ReleasePlayability::of(raw.elsewhere);
        let files: Vec<FileDetail> =
            raw.files.files.into_iter().map(FileDetail::from_raw).collect();
        let image_files: Vec<FileDetail> =
            raw.files.images.into_iter().map(FileDetail::from_raw).collect();
        let has_other_files = raw.files.has_others;
        let other_files: Vec<FileDetail> =
            raw.files.others.into_iter().map(FileDetail::from_raw).collect();
        let source_audio = raw.files.source_audio;

        let file_count = raw.files.count;
        let total_size = raw.files.total_size;
        let total_duration_ms = raw.total_duration_ms;

        // The gallery shows the cover first, then each of the release's other
        // image files. A cover made from one of the release's image files is
        // that file's entry, named Cover, so the picture shows once; a cover
        // made from art in an audio file, or that keeps a catalog image of its
        // own, is an entry of its own.
        let mut gallery = Vec::new();
        let mut own_entry = false;
        let cover_file = match (&ctx.cover, raw.cover.as_ref().map(|cover| &cover.source)) {
            (
                Some(cover_ref),
                Some(
                    bae_records::CoverSource::Original | bae_records::CoverSource::Embedded { .. },
                ),
            ) => {
                own_entry = true;
                gallery.push(GalleryItem {
                    id: "cover".to_string(),
                    label: GalleryLabel::Cover,
                    source: GallerySource::Cover(cover_ref.clone()),
                });
                None
            }
            (_, Some(bae_records::CoverSource::ReleaseFile { file_id })) => {
                gallery.push(GalleryItem {
                    id: file_id.clone(),
                    label: GalleryLabel::Cover,
                    source: GallerySource::ReleaseFile { file_id: file_id.clone() },
                });
                Some(file_id.clone())
            }
            _ => None,
        };
        // An image file has no stable bae path: the lightbox fetches its bytes
        // by file id through `read_gallery_bytes`, and coven reads them from
        // wherever they are — the user's own file on the one device holding it,
        // the cache once it is in storage.
        for f in image_files.iter().filter(|f| cover_file.as_ref() != Some(&f.id)) {
            gallery.push(GalleryItem {
                id: f.id.clone(),
                label: GalleryLabel::File { name: f.original_filename.clone() },
                source: GallerySource::ReleaseFile { file_id: f.id.clone() },
            });
        }
        // The count is the files statement's count of images, with the cover's
        // slot when the cover is an entry of its own.
        let gallery_item_count = raw.files.image_count + u32::from(own_entry);

        let name = ReleaseName::of(
            release.release_name.as_deref(),
            release.pressing.typed.year,
            &release.pressing.facts.media,
            raw.release_number,
        );

        // Route the slim row through `ReleaseSummary::from_raw` rather than build it
        // here.
        let summary = ReleaseSummary::from_raw(
            DbReleaseSummary {
                id: release.id.clone(),
                album_id: release.album_id.clone(),
                media: release.pressing.facts.media.clone(),
                remote,
                pinned: raw.pinned,
                upload: raw.upload,
                download: download.clone(),
                file_count,
                total_size,
                actions,
            },
            ctx.cover.clone(),
        );

        let download_status = release_download_status(
            summary.storage_state,
            &summary.storage_actions,
            download.as_ref(),
        );
        let move_to_this_device = release_move_to_this_device_status(download.as_ref());
        let shows_transfer_lines = summary.upload.is_some()
            || matches!(
                download_status,
                Some(
                    ReleaseDownloadStatus::Queued
                        | ReleaseDownloadStatus::Downloading
                        | ReleaseDownloadStatus::Failed { .. }
                )
            );
        ReleaseDetail {
            offers_playback: playability.plays_here(),
            shows_transfer_lines,
            download_status,
            move_to_this_device,
            summary,
            name,
            year: release.pressing.typed.year,
            distinct_year: distinct_year(release.pressing.typed.year, ctx.album_year),
            labels: release.pressing.typed.labels,
            facts: release.pressing.facts,
            total_duration_ms,
            tracks,
            track_groups,
            credits,
            files,
            other_files,
            has_other_files,
            source_audio,
            image_files,
            gallery_item_count,
            gallery_items: gallery,
            playability,
            records: raw.records,
            has_records: raw.has_records,
        }
    }
}

#[cfg(test)]
#[path = "release_tests.rs"]
mod tests;
