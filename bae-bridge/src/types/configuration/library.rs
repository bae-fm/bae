use super::super::*;

#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeSearchResults {
    pub albums: Vec<BridgeAlbumSearchResult>,
    pub artists: Vec<BridgeArtistSummary>,
    pub tracks: Vec<BridgeListedTrack>,
    pub composers: Vec<BridgeComposerSummary>,
    pub works: Vec<BridgeWorkSummary>,
    /// Whether the search found anything of any kind, which the empty state
    /// reads.
    pub found: bool,
    /// How many rows each section lists; a section with none shows nothing.
    pub section_counts: BridgeSearchSectionCounts,
}

/// How many rows each section of a search's results lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct BridgeSearchSectionCounts {
    pub albums: u64,
    pub artists: u64,
    pub tracks: u64,
    pub composers: u64,
    pub works: u64,
}

mirror_struct! {
    BridgeSearchSectionCounts = bae_views::SearchSectionCounts,
    from_core: pub(crate) fn,
    fields: { albums, artists, tracks, composers, works },
}

/// A track to play, with the release it is on.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeTopPlayable {
    pub release_id: String,
    pub track_id: String,
}

/// One track as a browse item shows it: Android Auto's playable item.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeBrowseTrack {
    pub id: String,
    pub title: String,
    pub duration_ms: u64,
    /// The release the track is on, which playing it starts.
    pub release_id: String,
    pub artist_line: BridgeCreditLine,
    /// The cover of the track's release, or `None`.
    pub cover: Option<BridgeImageRef>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeAlbumSearchResult {
    pub id: String,
    pub title: String,
    pub year: Option<i32>,
    pub artist_line: BridgeCreditLine,
    /// Reference to the album's cover (the primary release's cover), or `None`.
    /// The UI fetches the bytes by id and caches under `(id, version)`.
    pub cover: Option<BridgeImageRef>,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeReleaseRoleSummary {
    pub release_id: String,
    pub album_id: String,
    pub album_title: String,
    pub role: bae_bridge_shared::BridgeCreditRole,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeTrackRoleSummary {
    pub track: crate::types::BridgeListedTrack,
    pub person_id: String,
    pub person_name: String,
    pub role: bae_bridge_shared::BridgeCreditRole,
}

/// One row of a composer's page, in the page's order: its works, then its
/// unlinked release credits, then its unlinked track credits.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeComposerDetailRow {
    /// What a screen tells the row apart by.
    pub id: i64,
    /// The heading to draw above the row: set on the first row of each part
    /// of the page.
    pub heading: Option<BridgeComposerHeading>,
    pub item: BridgeComposerDetailItem,
}

/// The heading over a part of a composer's page.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Enum)]
pub enum BridgeComposerHeading {
    Works,
    Credits,
    Recordings,
}

/// What a row of a composer's page shows.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeComposerDetailItem {
    /// A work; `part` when it is listed under the work heading its group,
    /// which the page indents it below.
    Work {
        work: crate::types::BridgeWorkSummary,
        part: bool,
    },
    ReleaseCredit {
        credit: BridgeReleaseRoleSummary,
    },
    TrackCredit {
        credit: BridgeTrackRoleSummary,
    },
}

/// One child of a work as a media browser lists it: its parts, then the
/// releases that perform it.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeWorkChild {
    /// A work that is part of it.
    Part { work: crate::types::BridgeWorkSummary },
    /// A release that performs it.
    Release { release: crate::types::BridgeWorkReleaseSummary },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeComposerSortField {
    Name,
    WorkCount,
    LinkedReleaseCount,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeComposerSortCriterion {
    pub field: BridgeComposerSortField,
    pub direction: BridgeSortDirection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeArtistSortField {
    Name,
    AlbumCount,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeArtistSortCriterion {
    pub field: BridgeArtistSortField,
    pub direction: BridgeSortDirection,
}

/// What a Storage Manager row's storage state shows: where its files are, in
/// the order the list sorts by storage, or the download queue's entry for it.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeStorageRowStatus {
    /// The download queue holds a pin of it failed, with the error.
    DownloadFailed {
        error: String,
    },
    /// Its move to the cloud failed because this file's original changed
    /// since import; cancelling the release's transition ends the move.
    MoveFailed {
        file_name: String,
    },
    /// The download queue holds a move-to-this-device of it failed, with the error.
    MoveToThisDeviceFailed {
        error: String,
    },
    Uploading,
    Pinning {
        step: BridgeDownloadEntryStep,
    },
    /// The download queue holds a move-to-this-device of it, waiting or downloading.
    MovingToThisDevice {
        step: BridgeDownloadEntryStep,
    },
    OnOneDevice,
    Pinned,
    InStorage,
}

/// Where a release stands in the download queue while its files are coming to
/// this device or into a folder.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeDownloadEntryStep {
    /// Waiting its turn.
    Queued,
    /// Downloading.
    Running,
}

/// Column the Storage Manager can sort by.
#[derive(Debug, Clone, Copy, uniffi::Enum)]
pub enum BridgeStorageSortField {
    AlbumTitle,
    ArtistNames,
    Media,
    FileCount,
    TotalSize,
    /// Uploading, pinning, local, pinned, then in the cloud only, ascending.
    Storage,
    /// When the release was added, oldest first ascending.
    DateAdded,
}

#[derive(Debug, Clone, Copy, uniffi::Record)]
pub struct BridgeStorageSort {
    pub field: BridgeStorageSortField,
    pub direction: BridgeSortDirection,
}

/// Filter applied to the Storage Manager list: every release, the uploaded
/// ones, or the local ones.
#[derive(Debug, Clone, Copy, uniffi::Enum)]
pub enum BridgeStorageFilter {
    All,
    Remote,
    Local,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeQueueEntry {
    /// The row's id, unique across both lanes and never given to another row:
    /// every row is an entry of its own, so the same track queued twice is two
    /// rows. The UI keys each row on it and targets remove/reorder/skip at one
    /// row.
    pub entry_id: String,
    pub track: BridgeListedTrack,
}

/// One of the queue's two lanes as the screens show it: Up Next with all its
/// rows, or the context lane with the rows after the playing track.
/// Mirrors `bae_playback::QueueLane`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeQueueLane {
    Manual,
    Context,
}

mirror_enum! {
    BridgeQueueLane = bae_playback::QueueLane,
    into_core: pub(crate) fn,
    variants: { Manual, Context },
}

/// What the queue's screens show of its state apart from the Up Next rows,
/// which are their own read. Mirrors `bae_playback::QueueStatus`.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeQueueStatus {
    pub context: Option<BridgePlaybackContext>,
    /// Whether shuffle is on, which holds with no context too: the next play
    /// starts shuffled.
    pub shuffled: bool,
    pub repeat_mode: BridgeRepeatMode,
    pub has_next: bool,
    pub has_previous: bool,
    /// How many entries Up Next holds.
    pub up_next_count: u32,
    /// Whether nothing is to play after the playing track: Up Next is empty
    /// and the context lane holds no track past the playing one.
    pub is_empty: bool,
}

/// Which kind of source the context plays from, so the UI labels the section
/// (a release's "Playing from", a list of tracks, or the whole library). A
/// single- or multi-release source is both `Release` here — the queue pane's
/// "Playing from" title is the same for one album or several. A single
/// release's id stays in core (the UI labels by kind, not by id here).
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgePlaybackSourceKind {
    Release,
    Tracks,
    Library,
}

impl BridgePlaybackSourceKind {
    pub(crate) fn from_core(source: &bae_playback::ContextSource) -> Self {
        match source {
            bae_playback::ContextSource::Release(_) | bae_playback::ContextSource::Releases => {
                Self::Release
            }
            bae_playback::ContextSource::Tracks => Self::Tracks,
            bae_playback::ContextSource::Library => Self::Library,
        }
    }
}

/// The context lane (what the queue is playing from), delivered alongside the
/// manual lane so each UI renders the two as distinct sections: its kind
/// (release, list of tracks or library, for the section label). Its tracks are
/// the list `BridgeList::Upcoming`.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgePlaybackContext {
    pub kind: BridgePlaybackSourceKind,
    /// The display title of what the context plays from — the album title when
    /// the source is a single release, `None` for a multi-release source or
    /// the whole library. The UI appends it to the section label; the label
    /// prose itself stays UI-side (localized).
    pub source_title: Option<String>,
}

/// A storage setup that ended undone, and why: its line says storage isn't
/// set up and to set it up again.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeUndoneStorageSetup {
    /// Which setup it was, for dismissing it.
    pub operation: i64,
    pub error: BridgeError,
}
