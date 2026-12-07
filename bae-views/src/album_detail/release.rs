//! Resolved release types (`ReleaseSummary`, `ReleaseDetail`) and the pure
//! projections that produce them from raw DB aggregates.

use super::*;
use crate::DbReleaseSummary;
use bae_records::DbReleaseDetail;

/// What release detail reads beside the release's rows: its cover.
#[derive(Debug, Clone)]
pub(crate) struct ReleaseResolveCtx {
    pub(crate) cover: Option<ImageRef>,
}

/// What the album page shows of the release it shows. Its tracks, its files,
/// its credits and its storage are reads of their own.
#[derive(Debug, Clone, PartialEq)]
pub struct AlbumRelease {
    pub id: String,
    pub album_id: String,
    /// What a list of the album's releases calls this one.
    pub name: ReleaseName,
    pub cover: Option<ImageRef>,
    /// The release's year when it differs from its album's.
    pub distinct_year: Option<i32>,
    /// Every label the release is on, each with its catalog number.
    pub labels: Vec<bae_types::pressing::ReleaseLabel>,
    /// What the pressing is: its area, media, status, packaging and details.
    pub facts: bae_types::pressing::PressingFacts,
    /// Summed across all tracks, in milliseconds.
    pub total_duration_ms: u64,
    /// Whether this device can play the release now, and why not.
    pub playability: ReleasePlayability,
    /// Whether the page offers Play, Shuffle, Play next and Add to queue:
    /// exactly when this device can play the release.
    pub offers_playback: bool,
    /// How many pictures the release's gallery opens on: its image files, and
    /// its cover when that is none of them.
    pub gallery_item_count: u32,
}

impl AlbumRelease {
    pub(crate) fn from_raw(
        raw: bae_records::records::release_detail::DbAlbumPageRelease,
        album_year: Option<i32>,
        playability: ReleasePlayability,
    ) -> Self {
        let release = raw.release;
        let cover = bae_records::cover_ref(
            &release.id,
            raw.cover.as_ref().map(|cover| cover.version.clone()),
        );
        let own_entry = cover_is_its_own_entry(raw.cover.as_ref().map(|cover| &cover.source));
        AlbumRelease {
            name: ReleaseName::of(
                release.release_name.as_deref(),
                release.pressing.typed.year,
                &release.pressing.facts.media,
                raw.release_number,
            ),
            id: release.id,
            album_id: release.album_id,
            cover,
            distinct_year: distinct_year(release.pressing.typed.year, album_year),
            labels: release.pressing.typed.labels,
            facts: release.pressing.facts,
            total_duration_ms: raw.total_duration_ms,
            offers_playback: playability.plays_here(),
            playability,
            gallery_item_count: raw.image_count + u32::from(own_entry),
        }
    }
}

/// Whether a cover from `source` is a gallery entry of its own: one made from
/// art in an audio file, or that keeps a catalog image of its own, is none of
/// the release's image files.
fn cover_is_its_own_entry(source: Option<&bae_records::CoverSource>) -> bool {
    matches!(
        source,
        Some(bae_records::CoverSource::Original | bae_records::CoverSource::Embedded { .. })
    )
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
    /// Every label the release is on, each with its catalog number.
    pub labels: Vec<bae_types::pressing::ReleaseLabel>,
    /// What the pressing is: its area, media, status, packaging and details.
    pub facts: bae_types::pressing::PressingFacts,
    /// Summed across all tracks, in milliseconds. The UI formats it.
    pub total_duration_ms: u64,
    pub files: Vec<FileDetail>,
    /// The images bae can show: the gallery shows them, and no Files list
    /// holds them.
    pub image_files: Vec<FileDetail>,
    /// The cover, then every image file the release has — including cloud-only ones,
    /// which the lightbox fetches on demand.
    pub gallery_items: Vec<GalleryItem>,
    /// Every catalog's description of this release, in the order surfaces list
    /// catalogs. Empty when no catalog describes it.
    pub records: Vec<bae_catalogs::records::ReleaseRecord>,
}

impl ReleaseDetail {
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
    ) -> ReleaseDetail {
        let release = raw.release;

        let remote = raw.remote;
        let files: Vec<FileDetail> =
            raw.files.files.into_iter().map(FileDetail::from_raw).collect();
        let image_files: Vec<FileDetail> =
            raw.files.images.into_iter().map(FileDetail::from_raw).collect();

        let file_count = raw.files.count;
        let total_size = raw.files.total_size;
        let total_duration_ms = raw.total_duration_ms;

        // The gallery shows the cover first, then each of the release's other
        // image files. A cover made from one of the release's image files is
        // that file's entry, named Cover, so the picture shows once; a cover
        // made from art in an audio file, or that keeps a catalog image of its
        // own, is an entry of its own.
        let mut gallery = Vec::new();
        let cover_file = match (&ctx.cover, raw.cover.as_ref().map(|cover| &cover.source)) {
            (
                Some(cover_ref),
                Some(
                    bae_records::CoverSource::Original | bae_records::CoverSource::Embedded { .. },
                ),
            ) => {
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
                download,
                file_count,
                total_size,
                actions,
            },
            ctx.cover.clone(),
        );

        ReleaseDetail {
            summary,
            name,
            year: release.pressing.typed.year,
            labels: release.pressing.typed.labels,
            facts: release.pressing.facts,
            total_duration_ms,
            files,
            image_files,
            gallery_items: gallery,
            records: raw.records,
        }
    }
}

#[cfg(test)]
#[path = "release_tests.rs"]
mod tests;
