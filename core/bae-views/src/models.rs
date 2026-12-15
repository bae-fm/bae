//! The raw rows the library's views read, before they are resolved into
//! what a screen shows.

use bae_records::*;

/// The line under an artist's name in a list, a detail or a search result: how
/// many albums credit the artist.
pub fn album_count_line(count: u64) -> bae_types::count_label::CountLabel {
    bae_types::count_label::CountLabel { key: "core.library.album_count".to_string(), count }
}

/// The line under a composer's name: how many works the composer is credited
/// on.
pub fn work_count_line(count: u64) -> bae_types::count_label::CountLabel {
    bae_types::count_label::CountLabel { key: "core.library.work_count".to_string(), count }
}

/// Raw per-release slim aggregate for summary views (storage rows, release
/// pickers), which resolves into the display-ready
/// `crate::album_detail::ReleaseSummary`.
#[derive(Debug, Clone, PartialEq)]
pub struct DbReleaseSummary {
    pub id: String,
    pub album_id: String,
    pub media: Vec<bae_types::pressing::MediaCount>,
    /// Whether all audio files are attached for sharing.
    pub remote: bool,
    /// Whether this device keeps every file of the release pinned, as the
    /// release's listing counts its pinned files.
    pub pinned: bool,
    /// What of the release waits in this device's upload queue; `None` when
    /// nothing does.
    pub upload: Option<DbReleaseUpload>,
    /// The release's entry in this device's download queue; `None` when it
    /// has none.
    pub download: Option<bae_transfers::DownloadEntry>,
    pub file_count: i64,
    pub total_size: u64,
    /// The storage actions the release offers, as SQL decided them.
    pub actions: bae_transfers::DbStorageActions,
}
