//! The library as automation reads it: a release with its tracks, files
//! and gallery, the slim row a list shows, and what a search returns.
//!
//! Apart from the import types beside them: these describe what the
//! library already holds, not the folder being turned into a release.

use super::*;

#[derive(Debug, Clone, Serialize)]
pub(crate) struct AutomationRelease {
    pub summary: AutomationReleaseSummary,
    pub name: AutomationReleaseName,
    pub year: Option<i32>,
    pub labels: Vec<bae_types::pressing::ReleaseLabel>,
    pub facts: bae_types::pressing::PressingFacts,
    pub total_duration_ms: u64,
    pub tracks: Vec<AutomationTrackDetail>,
    pub track_groups: Vec<AutomationTrackGroup>,
    pub files: Vec<AutomationFileDetail>,
    pub image_files: Vec<AutomationFileDetail>,
    pub gallery_items: Vec<AutomationGalleryItem>,
    /// Every catalog's description of this release, in the order surfaces list
    /// catalogs. Empty when no catalog describes it.
    pub records: Vec<AutomationReleaseRecord>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct AutomationReleaseSummary {
    pub id: String,
    pub album_id: String,
    pub media: Vec<bae_types::pressing::MediaCount>,
    /// Where its files are, and whether this device keeps them offline.
    pub storage_state: AutomationReleaseStorageState,
    /// The transitions available right now, derived by the core.
    pub storage_actions: Vec<AutomationReleaseStorageAction>,
    /// How many of the release's files wait in this device's upload queue,
    /// and how many of those are being sent now; `None` when none waits.
    pub upload: Option<AutomationReleaseUpload>,
    /// Whether an upload or a transfer is under way, which leaves
    /// `storage_actions` empty.
    pub transitioning: bool,
    /// The release's failed move to the cloud, which leaves `storage_actions`
    /// empty until the `cancel` action ends it; `None` while no move failed.
    pub move_failure: Option<AutomationMoveFailure>,
    pub file_count: i64,
    pub total_size: u64,
    pub cover: Option<AutomationImageRef>,
}

/// A release's move to the cloud that failed: the file whose original changed
/// since import, and the text of the error behind the failure when coven kept
/// it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct AutomationMoveFailure {
    pub changed: String,
    pub detail: Option<String>,
}

/// A release's files in this device's upload queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(crate) struct AutomationReleaseUpload {
    pub queued: u32,
    pub uploading: u32,
}

/// Where a release's files are. The other device named alone has its audio, in
/// each library. Otherwise this computer has them when it keeps the library, and
/// elsewhere they are on this device alone or in the library's storage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case", tag = "place")]
pub(crate) enum AutomationReleaseStorageState {
    /// `unavailable` is the release's originals that this computer can't read.
    OnThisComputer {
        unavailable: Option<AutomationUnavailableOriginals>,
    },
    OnOtherDevice {
        device: String,
    },
    OnOneDevice,
    InStorage {
        pinned: bool,
    },
}

/// A release's files whose originals this computer can't read: what is wrong
/// with the first of them by name, that file's name, and how many files have the
/// same problem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(crate) struct AutomationUnavailableOriginals {
    pub problem: AutomationOriginalProblem,
    pub file_name: String,
    pub files: u32,
}

/// What is wrong with an original. Mirrors `coven::OriginalProblem`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum AutomationOriginalProblem {
    Missing,
    Changed,
    PermissionDenied,
    Unreadable,
}

mirror_enum! {
    AutomationOriginalProblem = coven::OriginalProblem,
    from_core: fn,
    variants: { Missing, Changed, PermissionDenied, Unreadable },
}

impl AutomationReleaseStorageState {
    pub(crate) fn from_core(state: bae_records::ReleaseStorageState) -> Self {
        use bae_records::ReleaseStorageState;
        match state {
            ReleaseStorageState::OnOtherDevice(device) => {
                Self::OnOtherDevice { device: device.name().to_owned() }
            }
            ReleaseStorageState::OnThisComputer { unavailable } => Self::OnThisComputer {
                unavailable: unavailable.map(|unavailable| AutomationUnavailableOriginals {
                    problem: AutomationOriginalProblem::from_core(unavailable.problem),
                    file_name: unavailable.file_name,
                    files: unavailable.files,
                }),
            },
            ReleaseStorageState::OnOneDevice => Self::OnOneDevice,
            ReleaseStorageState::InStorage { pinned } => Self::InStorage { pinned },
        }
    }
}

/// A storage transition a release allows. Mirrors
/// `bae_types::release_storage::ReleaseStorageAction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum AutomationReleaseStorageAction {
    Upload,
    Pin,
    Unpin,
    MoveToThisDevice,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct AutomationImageRef {
    pub id: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct AutomationTrackDetail {
    pub id: String,
    pub title: String,
    pub duration_ms: u64,
    pub person_names: String,
    pub position_text: String,
    pub position: AutomationTrackPosition,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub(crate) enum AutomationTrackPosition {
    Sided { side_letter: String, number: u32 },
    Disc { disc: u32, number: u32 },
    Flat { number: u32 },
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct AutomationTrackGroup {
    pub side: AutomationTrackSide,
    pub tracks: Vec<AutomationTrackDetail>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub(crate) enum AutomationTrackSide {
    Sided { side_letter: String },
    Disc { disc: u32 },
    Flat,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct AutomationFileDetail {
    pub id: String,
    pub original_filename: String,
    pub file_size: u64,
    pub is_image: bool,
    pub content_type: String,
    pub audio_format: Option<AutomationAudioFormat>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct AutomationAudioFormat {
    pub codec: String,
    pub sample_rate_hz: i64,
    pub bits_per_sample: Option<i64>,
    pub bitrate_kbps: Option<i64>,
    pub channels: i64,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct AutomationGalleryItem {
    pub id: String,
    pub label: AutomationGalleryLabel,
    pub source: AutomationGallerySource,
}

impl AutomationGalleryItem {
    pub(crate) fn from_core(item: bae_records::GalleryItem) -> Self {
        Self {
            id: item.id,
            label: match item.label {
                bae_records::GalleryLabel::Cover => AutomationGalleryLabel::Cover,
                bae_records::GalleryLabel::File { name } => AutomationGalleryLabel::File { name },
            },
            source: match item.source {
                bae_records::GalleryItemSource::Cover(image) => {
                    AutomationGallerySource::Cover { image: AutomationImageRef::from_core(image) }
                }
                bae_records::GalleryItemSource::ReleaseFile { file_id } => {
                    AutomationGallerySource::ReleaseFile { file_id }
                }
            },
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub(crate) enum AutomationGalleryLabel {
    Cover,
    File { name: String },
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub(crate) enum AutomationGallerySource {
    Cover { image: AutomationImageRef },
    ReleaseFile { file_id: String },
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct AutomationLibrarySearchResults {
    pub albums: Vec<AutomationAlbumSearchResult>,
    pub tracks: Vec<AutomationTrackSearchResult>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct AutomationAlbumSearchResult {
    pub id: String,
    pub title: String,
    pub year: Option<i32>,
    pub person_name: String,
    pub cover: Option<AutomationImageRef>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct AutomationTrackSearchResult {
    pub id: String,
    pub title: String,
    pub duration_ms: u64,
    pub album_id: String,
    pub album_title: String,
    pub person_name: String,
}
