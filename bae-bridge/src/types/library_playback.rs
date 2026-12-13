use super::{BridgeCoverChoice, BridgeCoverLabel, BridgeCreditLine, BridgeMediaCount};
use bae_bridge_shared::{
    BridgeCatalog, BridgeDurationClock, BridgeDurationUnits, BridgeImageRef, BridgeReleaseUpload,
    BridgeReplacedBy,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeDiscogsTokenStatus {
    NotConfigured,
    Valid,
    Unvalidated,
    Rejected,
}

/// What `save_discogs_token` did with a submitted key. The UI receives the
/// failure mode as a typed value, not a formatted string, so it can decide
/// whether to keep the draft (`Rejected`) or clear it. Desktop-only: the import
/// service that writes the key doesn't run on mobile.
#[cfg(desktop)]
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeDiscogsSaveOutcome {
    Valid,
    /// The key is stored but Discogs could not be reached to check it.
    Unvalidated,
    Rejected,
}

#[cfg(desktop)]
impl BridgeDiscogsSaveOutcome {
    pub(crate) fn from_core(check: bae_catalogs::providers::DiscogsCheck) -> Self {
        use bae_catalogs::providers::DiscogsCheck;
        match check {
            DiscogsCheck::Valid => Self::Valid,
            DiscogsCheck::Offline(_) => Self::Unvalidated,
            DiscogsCheck::Rejected => Self::Rejected,
        }
    }
}

/// The site whose mark a link to the catalog draws: the catalog's own where
/// the apps have one, else the plain website's.
#[uniffi::export]
pub fn bridge_catalog_site(
    catalog: bae_bridge_shared::BridgeCatalog,
) -> crate::types::BridgeLinkSite {
    use crate::types::BridgeLinkSite as S;
    use bae_bridge_shared::BridgeCatalog as C;
    match catalog {
        C::MusicBrainz => S::MusicBrainz,
        C::Discogs => S::Discogs,
        C::AllMusic => S::AllMusic,
        C::Bandcamp => S::Bandcamp,
        C::Wikidata => S::Wikidata,
        C::AppleMusic | C::Deezer | C::Genius | C::MusikSammler | C::RateYourMusic | C::Spotify => {
            S::Website
        }
    }
}

/// One catalog's key for an entity, whose kind is stated by its containing field. Mirrors
/// `bae_catalogs::records::MetadataRef`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeMetadataRef {
    pub catalog: BridgeCatalog,
    pub key: String,
}

#[cfg(desktop)]
impl BridgeMetadataRef {
    pub(crate) fn from_core(release_ref: bae_catalogs::records::MetadataRef) -> Self {
        Self {
            catalog: BridgeCatalog::from_core(release_ref.catalog()),
            key: release_ref.key().to_string(),
        }
    }
}

/// A coven store registered on this device, with its current committed name.
/// Mirrors `LibraryInfo`.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeLibrary {
    pub id: String,
    /// `None` when coven can't read the store's name
    /// ([`BridgeLibraryState::NameUnreadable`]).
    pub name: Option<String>,
    pub path: String,
    pub state: BridgeLibraryState,
    pub is_active: bool,
    /// Whether opening it goes on: it opens, or opening it finishes the
    /// reset, restore or removal that stopped partway. False when its
    /// settings or name can't be read. Mirrors `LibraryState::offers_open`.
    pub offers_open: bool,
}

/// The libraries registered on this device, in the order the device lists
/// them, and which ones the next and previous library commands open. Mirrors
/// `LibraryListing`.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeLibraryListing {
    pub libraries: Vec<BridgeLibrary>,
    /// The libraries the next and previous library commands open, when
    /// the active library opens and another listed library opens too.
    pub active_neighbors: Option<BridgeLibraryNeighbors>,
}

/// The ids of the libraries that open after and before the active one,
/// wrapping at the listing's ends. Mirrors `LibraryNeighbors`.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeLibraryNeighbors {
    pub next_id: String,
    pub previous_id: String,
}

mirror_struct! {
    BridgeLibraryNeighbors = bae_app_dir::LibraryNeighbors,
    from_core: pub(crate) fn,
    fields: { next_id, previous_id },
}

/// Whether a library on this device opens, and where it is stored. Mirrors
/// `LibraryState`.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeLibraryState {
    /// It opens: stored in its storage, or on this device only (`None`).
    Openable { storage: Option<super::BridgeStorageLocation> },
    /// Its storage settings can't be read, which keeps it from opening.
    Unreadable { error: super::BridgeError },
    /// Its name can't be read, which keeps it from opening; its row shows
    /// its id, and removing it deletes its files.
    NameUnreadable,
    /// A reset or a restore of this device's copy stopped partway; it opens
    /// once the call `by` names runs again and finishes it.
    ReplacementUnfinished {
        by: BridgeReplacedBy,
        /// The `Core` table key of the line that says so.
        line_key: String,
    },
    /// This device is removing it, and the removal stopped partway; it never
    /// opens again, and finishing the removal ends it.
    DeletionUnfinished {
        /// The `Core` table key of the line that says so.
        line_key: String,
    },
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeAlbum {
    pub id: String,
    pub title: String,
    pub year: Option<i32>,
    pub is_compilation: bool,
    /// The album's credit line: each credit's printed name, with the join its
    /// source prints after it. The apps word it in the viewer's language.
    pub artist_line: BridgeCreditLine,
    /// The album's primary release, its lowest-ordered one: it provides the
    /// album's cover art and is the default playback target.
    /// `set_album_primary_release` orders another release first.
    pub primary_release_id: String,
    /// Reference to the album's cover (the primary release's cover), or `None`
    /// when it has no cover. The UI fetches the bytes by id and caches under
    /// `(id, version)`; the version moves when the cover changes.
    pub cover: Option<BridgeImageRef>,
}

/// Where a release's files are: on the one device holding its originals, or
/// in storage, with whether this device keeps them offline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeReleaseStorageState {
    OnOneDevice,
    InStorage { pinned: bool },
}

mirror_enum! {
    BridgeReleaseStorageState = bae_views::album_detail::ReleaseStorageState,
    from_core: pub fn,
    variants: { OnOneDevice, InStorage { pinned } },
}

/// A storage transition available from the release "Storage…" sheet.
/// Mirrors `bae_types::release_storage::ReleaseStorageAction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeReleaseStorageAction {
    Upload,
    Pin,
    Unpin,
    MoveToThisDevice,
}

impl BridgeReleaseStorageAction {
    pub fn from_core(value: bae_types::release_storage::ReleaseStorageAction) -> Self {
        use bae_types::release_storage::ReleaseStorageAction as A;
        match value {
            A::Upload => Self::Upload,
            A::MoveToThisDevice => Self::MoveToThisDevice,
            A::Pin => Self::Pin,
            A::Unpin => Self::Unpin,
        }
    }
}

impl BridgeReleaseStorageAction {
    fn transfer_loc_key(self) -> &'static str {
        match self {
            Self::Pin => "core.transfer.action.pin",
            Self::Unpin => "core.transfer.action.unpin",
            Self::Upload => "core.transfer.action.upload",
            Self::MoveToThisDevice => "core.transfer.action.move_to_this_device",
        }
    }
}

/// Localization key for a transfer's present-continuous progress verb
/// ("Pinning for offline"). The UI resolves it against the `Core` table.
#[uniffi::export]
pub fn bridge_transfer_action_key(action: BridgeReleaseStorageAction) -> String {
    action.transfer_loc_key().to_string()
}

/// Slim per-release row for list views (storage manager, release pickers). The
/// fat sibling is `BridgeRelease`; the bridge mirrors each half as its own type
/// so UI consumers can populate separate summary and detail stores.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeReleaseSummary {
    pub id: String,
    pub album_id: String,
    /// What the release is made of, each carrier with its count.
    pub media: Vec<BridgeMediaCount>,
    /// The same media worded, as [`bae_bridge_shared::bridge_media_terms`] words
    /// them, so a surface draws them with no call into the bridge.
    pub media_terms: Vec<bae_bridge_shared::BridgeFactTerm>,
    /// Storage transitions available right now, gated by the core on whether
    /// the library syncs, and empty while an upload or a transfer of the
    /// release is under way. The Storage Manager row context menu renders
    /// these.
    pub storage_actions: Vec<BridgeReleaseStorageAction>,
    /// What of the release waits in this device's upload queue; `None` when
    /// nothing does.
    pub upload: Option<BridgeReleaseUpload>,
    pub file_count: i64,
    pub total_size: u64,
    /// Reference to this release's own cover (image id + version), or `None` when
    /// it has no cover. Keyed on the release id so each release renders its own
    /// art; the UI caches the bytes under `(id, version)`.
    pub cover: Option<BridgeImageRef>,
}

/// The side or disc a release's tracks sit on, which every screen, error and
/// prompt names by its heading ([`BridgeSideHeading`]). `Flat` has no
/// heading: the tracks of a release of one medium that is not a record or a
/// cassette.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeTrackSide {
    Sided { side_letter: String },
    Disc { disc: u32 },
    Flat,
}

mirror_enum! {
    BridgeTrackSide = bae_types::mediums::TrackSide,
    from_core: pub(crate) fn,
    #[cfg(desktop)]
    into_core: pub(crate) fn,
    variants: { Sided { side_letter }, Disc { disc }, Flat },
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeTrackGroup {
    /// The side or disc the group's tracks sit on, which heads the group.
    pub side: BridgeTrackSide,
    pub tracks: Vec<BridgeTrack>,
    /// Playing time of this group's tracks, in the same words as
    /// `BridgeRelease::total_duration`, or `None` when no track reports a
    /// length. Shown under each disc of a multi-disc release.
    pub total_duration: Option<BridgeDurationUnits>,
    /// Whether the release has more than one group, so each shows its own
    /// playing time beside the release's.
    pub shows_time: bool,
    /// The index in `tracks` of the first track in the second column, or
    /// none when one column holds every track.
    pub second_column_start: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeTrack {
    pub id: String,
    pub title: String,
    /// The track length as a clock label's fields ("3:07"). Core-rendered at
    /// conversion so a track row reads a field instead of an FFI call; the UI
    /// formats the fields for its locale.
    pub duration_clock: BridgeDurationClock,
    /// The artist to show on the track row, or `None` for none. Core sets it
    /// only for a compilation, where the album header names no single artist;
    /// on a single-artist album the row would only repeat the header. The UI
    /// renders it when present rather than deciding for itself.
    pub display_artist: Option<BridgeCreditLine>,
    /// Core-rendered position string: "A1"/"3"/"5", or the stable prefix
    /// when the source has no track number.
    pub position_text: String,
    /// How the track's row shows this person's rating of it.
    pub rating: crate::types::BridgeTrackRating,
}

/// Localization key for a channel count's word ("Mono"/"Stereo"), or `None` for
/// counts the UI renders as "{n}ch". One source of the keys for every platform.
#[uniffi::export]
pub fn bridge_audio_channels_key(channels: i64) -> Option<String> {
    match channels {
        1 => Some("core.audio.channels.mono".to_string()),
        2 => Some("core.audio.channels.stereo".to_string()),
        _ => None,
    }
}

#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeRepeatMode {
    Off,
    Track,
    Context,
}

mirror_enum! {
    BridgeRepeatMode = bae_playback::RepeatMode,
    from_core: pub fn,
    into_core: pub fn,
    variants: { Off, Track, Context },
}

/// The mode a repeat button steps to next. Playback only accepts an absolute
/// mode, so the button computes its target from the one it renders — but which
/// mode follows which is core's answer, not each app's.
#[uniffi::export]
pub fn bridge_next_repeat_mode(mode: BridgeRepeatMode) -> BridgeRepeatMode {
    BridgeRepeatMode::from_core(mode.into_core().next())
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeRemoteCover {
    pub cover_choice: BridgeCoverChoice,
    /// The service that serves the image ("Cover Art Archive", "Discogs"), a
    /// proper noun.
    pub source_name: String,
    pub label: BridgeCoverLabel,
}
