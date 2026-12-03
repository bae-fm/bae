use super::{
    BridgeCoverChoice, BridgeCoverLabel, BridgeCreditLine, BridgeGalleryLabel, BridgeMediaCount,
    BridgePressingFacts, BridgeReleaseName, BridgeReleasePlayability,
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

/// A service that publishes descriptions of releases. Mirrors
/// `bae_catalogs::catalog::Catalog`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeCatalog {
    MusicBrainz,
    Discogs,
    AllMusic,
    AppleMusic,
    Bandcamp,
    Deezer,
    Genius,
    MusikSammler,
    RateYourMusic,
    Spotify,
    Wikidata,
}

impl BridgeCatalog {
    /// The catalog's own name, for a surface that says where a description
    /// came from.
    ///
    /// A brand, so it is the same in every language and carries no catalog
    /// key — and the service's full name rather than a code, because the name
    /// is what the person recognises.
    pub fn name(self) -> &'static str {
        self.into_core().display_name()
    }
}

/// The name of the catalog a description came from — "MusicBrainz",
/// "Discogs", "Rate Your Music".
///
/// A catalog's name is a brand, so the apps show it untranslated and it needs
/// no catalog key.
#[uniffi::export]
pub fn bridge_catalog_name(catalog: crate::types::BridgeCatalog) -> String {
    catalog.name().to_string()
}

/// The site whose mark a link to the catalog draws: the catalog's own where
/// the apps have one, else the plain website's.
#[uniffi::export]
pub fn bridge_catalog_site(catalog: crate::types::BridgeCatalog) -> crate::types::BridgeLinkSite {
    use crate::types::{BridgeCatalog as C, BridgeLinkSite as S};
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

mirror_enum! {
    BridgeCatalog = bae_catalogs::catalog::Catalog,
    from_core: pub fn,
    into_core: pub fn,
    variants: {
        MusicBrainz,
        Discogs,
        AllMusic,
        AppleMusic,
        Bandcamp,
        Deezer,
        Genius,
        MusikSammler,
        RateYourMusic,
        Spotify,
        Wikidata,
    },
}

/// A catalog that answers questions — a search, a disc ID, a barcode — and
/// so the one a switch, a run's provider, or a search's part names. Mirrors
/// `bae_catalogs::catalog::LookupCatalog`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeLookupCatalog {
    MusicBrainz,
    Discogs,
}

mirror_enum! {
    BridgeLookupCatalog = bae_catalogs::catalog::LookupCatalog,
    from_core: pub fn,
    into_core: pub fn,
    variants: { MusicBrainz, Discogs },
}

/// One catalog's key for an entity, whose kind is stated by its containing field. Mirrors
/// `bae_catalogs::records::MetadataRef`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeMetadataRef {
    pub catalog: BridgeCatalog,
    pub key: String,
}

/// A release on a catalog that answers lookups: one bae can fetch and pick.
/// Mirrors `bae_catalogs::records::LookupRef`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeLookupRef {
    pub catalog: BridgeLookupCatalog,
    pub key: String,
}

#[cfg(desktop)]
impl BridgeLookupRef {
    pub(crate) fn from_core(release: bae_catalogs::records::LookupRef) -> Self {
        Self {
            catalog: BridgeLookupCatalog::from_core(release.catalog()),
            key: release.key().to_string(),
        }
    }

    pub(crate) fn into_core(self) -> bae_catalogs::records::LookupRef {
        bae_catalogs::records::LookupRef::new(self.catalog.into_core(), self.key)
    }
}

/// A catalog link displayed by the native UI. Core resolves whether its page
/// names a pressing or an album before projecting the URL, and hands it over
/// parsed.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeReleaseRecord {
    pub catalog: BridgeCatalog,
    pub url: url::Url,
}

impl BridgeReleaseRecord {
    /// Native surfaces render catalog links; identity matching remains in core.
    pub(crate) fn from_core(record: bae_catalogs::records::ReleaseRecord) -> Self {
        Self { catalog: BridgeCatalog::from_core(record.catalog()), url: record.page() }
    }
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

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeCloudProvider {
    S3,
    Dropbox,
    OneDrive,
    CloudKit,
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

/// The call that began replacing this device's copy of a library, and the
/// only one of the two that finishes it: `Reset` is `reset_device`,
/// `Restore` is `restore_replacing_device` with the person's current restore
/// code. `resume_replacement` finishes either without the code. Mirrors
/// coven's `ReplacedBy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeReplacedBy {
    Reset,
    Restore,
}

mirror_enum! {
    BridgeReplacedBy = coven::ReplacedBy,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    variants: { Reset, Restore },
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeLibraryImageType {
    Cover,
    Artist,
    ArtistPicture,
}

mirror_enum! {
    BridgeLibraryImageType = bae_records::LibraryImageType,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    variants: { Cover, Artist, ArtistPicture },
}

/// A reference to a curated library image (a release cover or an artist
/// portrait): the image kind, subject id, and content version. The UI passes the
/// whole ref to `fetch_library_image`, so core dispatches to the known
/// image namespace.
/// `version` is the coven file the image's row names, with the device that has
/// the file while it is on one device only, so it moves whenever the bytes do
/// and again when such a file is stored. Mirrors
/// `bae_records::ImageRef`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeImageRef {
    pub id: String,
    pub version: String,
    pub image_type: BridgeLibraryImageType,
}

mirror_struct! {
    BridgeImageRef = bae_records::ImageRef,
    from_core: pub fn,
    into_core: pub fn,
    fields: { id, version, image_type: (BridgeLibraryImageType) },
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeAlbum {
    pub id: String,
    pub title: String,
    pub year: Option<i32>,
    pub is_compilation: bool,
    /// The album's credit line: each credit's printed name, with the join its
    /// source prints after it. The apps word it in the viewer's language.
    pub artist_line: BridgeCreditLine,
    /// All release IDs for this album, in album order
    pub release_ids: Vec<String>,
    /// The album's primary release, its lowest-ordered one: it provides the
    /// album's cover art and is the default playback target.
    /// `set_album_primary_release` orders another release first.
    pub primary_release_id: String,
    /// Reference to the album's cover (the primary release's cover), or `None`
    /// when it has no cover. The UI fetches the bytes by id and caches under
    /// `(id, version)`; the version moves when the cover changes.
    pub cover: Option<BridgeImageRef>,
}

/// One row of the album grid: an album, listed once when the grid is flat and
/// under each artist its credits show when grouped by artist.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeAlbumAppearance {
    pub album: BridgeAlbum,
    /// Another device alone holds at least one audio file of the primary release.
    pub primary_release_unplayable: bool,
    /// The credit line this card shows: all credits in the flat grid, or
    /// the other credits, if any, in an artist's group.
    pub display_artist_line: Option<BridgeCreditLine>,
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
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeReleaseSummary {
    pub id: String,
    pub album_id: String,
    /// What the release is made of, each carrier with its count.
    pub media: Vec<BridgeMediaCount>,
    /// The same media worded, as [`crate::types::bridge_media_terms`] words
    /// them, so a surface draws them with no call into the bridge.
    pub media_terms: Vec<crate::types::BridgeFactTerm>,
    /// Where its files are, and whether this device keeps them offline.
    pub storage_state: BridgeReleaseStorageState,
    /// Storage transitions available right now, gated by the core on whether the library
    /// syncs, and empty while the release is `transitioning`. The Storage
    /// Manager row context menu renders these.
    pub storage_actions: Vec<BridgeReleaseStorageAction>,
    /// What of the release waits in this device's upload queue; `None` when
    /// nothing does.
    pub upload: Option<BridgeReleaseUpload>,
    /// Whether an upload or a transfer is under way, which offers only
    /// cancelling.
    pub transitioning: bool,
    pub file_count: i64,
    pub total_size: u64,
    /// Reference to this release's own cover (image id + version), or `None` when
    /// it has no cover. Keyed on the release id so each release renders its own
    /// art; the UI caches the bytes under `(id, version)`.
    pub cover: Option<BridgeImageRef>,
}

/// A release's files in this device's upload queue: how many wait and how
/// many are being sent now. Mirrors `ReleaseUpload`; how far and how fast
/// they go is the release's upload transfer.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeReleaseUpload {
    pub progress: crate::types::BridgeUploadProgress,
    /// How many of the release's files are uploading, queued and stored,
    /// each left out at zero.
    pub summary: Vec<crate::types::BridgeTransferCount>,
    /// The name of the file whose missing original its move waits for,
    /// while none of its files is being sent.
    pub missing: Option<String>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeRelease {
    pub id: String,
    pub album_id: String,
    /// What a list of the album's releases calls this one.
    pub name: BridgeReleaseName,
    /// The release's edition line as the parts a surface joins with
    /// `core.audio.list_separator`: its year when it differs from its
    /// album's, each label with its catalog numbers, then where it was
    /// released. Empty when the release states none of them. Carried rather
    /// than asked for, as are the media and the details, so a surface draws
    /// the release with no call into the bridge, as Android's preview
    /// renderer has to.
    pub edition_terms: Vec<crate::types::BridgeFactTerm>,
    /// What the pressing is: where it was released, its media, status,
    /// packaging and Discogs details.
    pub facts: BridgePressingFacts,
    /// The facts' media alone, worded, as the release's summary carries
    /// them.
    pub media_terms: Vec<crate::types::BridgeFactTerm>,
    /// The facts' details line, as [`crate::types::bridge_pressing_details`]
    /// words it.
    pub pressing_details: Vec<crate::types::BridgeFactTerm>,
    /// Where its files are, and whether this device keeps them offline.
    pub storage_state: BridgeReleaseStorageState,
    /// Storage transitions available right now, gated by the core on whether the library
    /// syncs, and empty while the release is `transitioning`.
    pub storage_actions: Vec<BridgeReleaseStorageAction>,
    /// What of the release waits in this device's upload queue; `None` when
    /// nothing does.
    pub upload: Option<BridgeReleaseUpload>,
    /// Whether an upload or a transfer is under way, which offers only
    /// cancelling.
    pub transitioning: bool,
    pub tracks: Vec<BridgeTrack>,
    pub track_groups: Vec<BridgeTrackGroup>,
    /// Who did what on the release and its tracks, in every role, by role and
    /// artist.
    pub credits: Vec<crate::types::BridgeCreditRow>,
    pub source_audio: Option<BridgeSourceAudioSummary>,
    /// The files no track plays from, in the release's file order: a cue sheet,
    /// a rip log, an image bae cannot show.
    pub other_files: Vec<BridgeFile>,
    /// Whether any file is one no track plays from.
    pub has_other_files: bool,
    /// The images bae can show, which the gallery shows and no Files list holds.
    pub image_files: Vec<BridgeFile>,
    /// Cover slot first (if the release has one), then every image file the
    /// release has. Each item's bytes are read through
    /// `fetch_release_image`, which takes the item's `source` and
    /// dispatches the read. Consumers render this as-is.
    pub gallery_items: Vec<BridgeGalleryItem>,
    /// How many items `gallery_items` holds. The album page opens the gallery
    /// and words its page counter from this count.
    pub gallery_item_count: u32,
    /// Whether this device can play the release now, and why not.
    pub playability: BridgeReleasePlayability,
    /// Whether the release's page offers Play, Shuffle, Play next and Add to
    /// queue: exactly when this device can play it.
    pub offers_playback: bool,
    /// Whether the release's page shows a transfer row: its files upload from
    /// this device, even when it can't play them, or its pin waits, runs or
    /// has failed.
    pub shows_transfer_lines: bool,
    /// Where the release stands in being moved to this device, which core decides from
    /// its entry in the download queue; `None` when it is not being made
    /// local.
    pub move_to_this_device: Option<crate::types::BridgeMoveToThisDeviceStatus>,
    /// The download control's state for the release, which core decides from
    /// its entry in the download queue; `None` when there is no control to
    /// show.
    pub download_status: Option<crate::types::BridgeReleaseDownloadStatus>,
    /// Every catalog's description of this release, in the order surfaces list
    /// catalogs. Empty when no catalog describes it.
    pub records: Vec<BridgeReleaseRecord>,
    /// Whether any catalog describes this release.
    pub has_records: bool,
    /// Total playing time across all tracks, as the words it reads in, or `None`
    /// when no track reports a length. The raw sum does not cross: with the
    /// milliseconds in hand a UI could name the total its own way, which is how
    /// the three platforms came to disagree about it.
    pub total_duration: Option<BridgeDurationUnits>,
    pub file_count: i64,
    pub total_size: u64,
    /// Reference to this release's own cover (image id + version), or `None` when
    /// it has no cover. Mirrors `BridgeReleaseSummary.cover` so a summary rebuilt
    /// from this fat payload keeps its per-release art.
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

/// The heading that names a side or disc on every screen, prompt and error:
/// a record's or cassette's lettered side ("Side A"), or a disc of a
/// release of several mediums ("Disc 2"). Each app words it from the
/// catalog's `core.track.side`, which takes the side's letters as `letter`,
/// and `core.track.disc`, which takes the disc's number as `disc`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSideHeading {
    Sided { side_letter: String },
    Disc { disc: u32 },
}

mirror_enum! {
    BridgeSideHeading = bae_types::mediums::SideHeading,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    variants: { Sided { side_letter }, Disc { disc } },
}

#[derive(Debug, Clone, uniffi::Record)]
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

#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeTrack {
    pub id: String,
    pub title: String,
    /// Raw track length in milliseconds. Retained alongside `duration_clock`
    /// because a consumer needs the number itself — the media session's
    /// metadata states it for a queued track.
    pub duration_ms: u64,
    /// The track length as a clock label's fields ("3:07"). Core-rendered at
    /// conversion so a track row reads a field instead of an FFI call; the UI
    /// formats the fields for its locale.
    pub duration_clock: BridgeDurationClock,
    /// Effective credit line for display, as for `BridgeAlbum` (the track's own
    /// artists when it has per-track artist rows, otherwise the album
    /// artists). Always populated.
    pub artist_line: BridgeCreditLine,
    /// The artist to show on the track row, or `None` for none. Core sets it
    /// only for a compilation, where the album header names no single artist;
    /// on a single-artist album the row would only repeat the header. The UI
    /// renders it when present rather than deciding for itself.
    pub display_artist: Option<BridgeCreditLine>,
    /// Core-rendered position string: "A1"/"3"/"5", or the stable prefix
    /// when the source has no track number.
    pub position_text: String,
    /// The works the track performs, in the order it performs them.
    pub works: Vec<BridgeTrackWork>,
    /// How the track's row shows this person's rating of it.
    pub rating: crate::types::BridgeTrackRating,
}

/// A work a track performs.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeTrackWork {
    pub work_id: String,
    pub title: String,
    /// The work's composers in credit order; `None` when it has none.
    pub composer_names: Option<String>,
}

/// Mirror of bae-library's `DurationClock` — the fields a clock label shows, for
/// every place a duration reads as "3:07" / "1:12:34" / "-0:42": a track's
/// length, the elapsed position, the remaining countdown.
///
/// The UI renders these numbers and nothing else: `:` between the fields, every
/// field after the first zero-padded to two digits, a leading `-` when
/// `negative`. It never decides which fields to show — `hours` being `Some` is
/// core's answer, as is `bridge_clock` returning `None` (nothing to label).
/// Digits are the UI's because the locale never crosses the bridge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct BridgeDurationClock {
    pub negative: bool,
    /// Set from one hour up, and only then.
    pub hours: Option<u64>,
    pub minutes: u32,
    pub seconds: u32,
}

mirror_struct! {
    BridgeDurationClock = bae_util::duration::DurationClock,
    from_core: pub(super) fn,
    fields: { negative, hours, minutes, seconds },
}

impl BridgeDurationClock {
    /// The clock for a duration in milliseconds, or `None` when there is nothing
    /// to label (an absent duration, or a negative one — a gap in the data, not
    /// a short track).
    pub(crate) fn from_millis(ms: Option<i64>) -> Option<Self> {
        bae_util::duration::DurationClock::from_millis(ms).map(Self::from_core)
    }

    /// The clock for a track's length, which every track has. Pre-computed onto
    /// the static row types at conversion.
    pub(crate) fn of_length(ms: u64) -> Self {
        Self::from_core(bae_util::duration::DurationClock::of_length(ms))
    }
}

/// Mirror of bae-library's `DurationUnits` — a duration named in words ("39 min",
/// "3 hr", "3 hr, 42 min"), which is what a release's total playing time reads
/// as. Distinct from [`BridgeDurationClock`], which counts time rather than
/// naming an amount of it, and which always has minutes and seconds.
///
/// The variants are the label's shape: a component that would be zero does not
/// exist, so no UI has to filter one out. Each maps to the `core.duration.*`
/// catalog messages — the words and the join between them belong to the catalog.
///
/// No variant carries a field whose name is the variant's own: that generates a
/// C# member named the same as its enclosing type, which does not compile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeDurationUnits {
    HoursOnly { hours: u64 },
    MinutesOnly { minutes: u64 },
    HoursAndMinutes { hours: u64, minutes: u64 },
}

mirror_enum! {
    BridgeDurationUnits = bae_util::duration::DurationUnits,
    from_core: pub(crate) fn,
    variants: {
        HoursOnly { hours },
        MinutesOnly { minutes },
        HoursAndMinutes { hours, minutes },
    },
}

/// The clock for a duration, or `None` when there is nothing to label — an
/// absent duration, or a negative one (a gap in the data, not a short track).
#[uniffi::export]
pub fn bridge_clock(ms: Option<i64>) -> Option<BridgeDurationClock> {
    BridgeDurationClock::from_millis(ms)
}

/// The two clocks a seek bar shows. Mirror of bae-util's `SeekBarClocks`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct BridgeSeekBarClocks {
    /// Pregap countdown before track start; elapsed or remaining afterward,
    /// per `show_remaining_time`.
    pub leading: BridgeDurationClock,
    /// The track's total length; `None` when it is not known.
    pub trailing: Option<BridgeDurationClock>,
}

mirror_struct! {
    BridgeSeekBarClocks = bae_util::duration::SeekBarClocks,
    from_core: fn,
    fields: { leading: (BridgeDurationClock), trailing: (opt BridgeDurationClock) },
}

/// The seek bar's two labels, for a position within a track.
///
/// Named apart from the record it returns: uniffi-bindgen-cs would otherwise emit
/// a C# method whose name is the type's, and Windows has no compiler here.
///
/// `show_remaining` is the user's `show_remaining_time` config, which the UI
/// reads off the config mirror and never stores itself. The pregap countdown
/// overrides it while `position_ms` is negative. A `duration_ms` of `None` is a
/// track whose length is unknown: no total, and no end countdown.
#[uniffi::export]
pub fn bridge_seek_bar(
    position_ms: i64,
    duration_ms: Option<u64>,
    show_remaining: bool,
) -> BridgeSeekBarClocks {
    BridgeSeekBarClocks::from_core(bae_util::duration::SeekBarClocks::new(
        position_ms,
        duration_ms,
        show_remaining,
    ))
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeFile {
    pub id: String,
    pub original_filename: String,
    /// The file's own name, past its folders.
    pub name: String,
    /// The folders above it in the release's folder ("Disc 1"); `None` at
    /// the folder's top.
    pub folder: Option<String>,
    pub kind: BridgeFileKind,
    pub file_size: u64,
    pub content_type: String,
    pub is_image: bool,
    /// Structured audio format; `None` for non-audio files. The UI composes the
    /// one-line descriptor from it.
    pub audio_format: Option<BridgeAudioFormat>,
}

/// What kind of file a release file is. Mirrors `FileKind`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeFileKind {
    /// Audio, with its format's name ("FLAC").
    Audio {
        format: String,
    },
    /// An image, with its format's name ("JPEG").
    Image {
        format: String,
    },
    DamagedImage,
    CueSheet,
    RipLog,
    AccurateRipReport,
    Playlist,
    Text,
    Pdf,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSourceAudioLayout {
    File,
    Cue,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeSourceAudioDescriptor {
    pub layout: BridgeSourceAudioLayout,
    pub format: BridgeAudioFormat,
}

/// A release's audio: one format — a lossy one at the release's average
/// bitrate — or the facts its files disagree on.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeSourceAudioSummary {
    Uniform { descriptor: BridgeSourceAudioDescriptor },
    Mixed { differences: Vec<BridgeSourceAudioDifference> },
}

/// One fact a release's files disagree on, and its values, each once. A
/// surface lists the values with its locale's list formatter.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeSourceAudioDifference {
    Layout { layouts: Vec<BridgeSourceAudioLayout> },
    Codec { codecs: Vec<String> },
    SampleRate { sample_rates_hz: Vec<i64> },
    BitDepth { bits_per_sample: Vec<i64> },
    Channels { channels: Vec<i64> },
}

mirror_enum! {
    BridgeSourceAudioLayout = bae_records::source_audio::SourceAudioLayout,
    from_core: pub(crate) fn,
    variants: { File, Cue },
}

mirror_struct! {
    BridgeSourceAudioDescriptor = bae_records::source_audio::SourceAudioDescriptor,
    from_core: pub(crate) fn,
    fields: { layout: (BridgeSourceAudioLayout), format: (BridgeAudioFormat) },
}

mirror_enum! {
    BridgeSourceAudioSummary = bae_records::source_audio::SourceAudioSummary,
    from_core: pub(crate) fn,
    variants: {
        Uniform { descriptor: (BridgeSourceAudioDescriptor) },
        Mixed { differences: (each BridgeSourceAudioDifference) },
    },
}

mirror_enum! {
    BridgeSourceAudioDifference = bae_records::source_audio::SourceAudioDifference,
    from_core: pub(crate) fn,
    variants: {
        Layout { layouts: (each BridgeSourceAudioLayout) },
        Codec { codecs },
        SampleRate { sample_rates_hz },
        BitDepth { bits_per_sample },
        Channels { channels },
    },
}

#[cfg(test)]
#[path = "library_playback_tests.rs"]
mod source_audio_bridge_tests;

/// Mirror of bae-library's `AudioFormat`. The UI composes "FLAC · 44.1 kHz ·
/// 16-bit · Stereo" from these parts: the codec is a proper noun, the channel
/// count maps to a localized word (`bridge_audio_channels_key`), and numbers
/// format per locale.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeAudioFormat {
    pub codec: String,
    pub sample_rate_hz: i64,
    pub bits_per_sample: Option<i64>,
    pub bitrate_kbps: Option<i64>,
    pub channels: i64,
}

mirror_struct! {
    BridgeAudioFormat = bae_types::audio_format::AudioFormat,
    from_core: pub(crate) fn,
    #[cfg(desktop)]
    into_core: pub(crate) fn,
    fields: { codec, sample_rate_hz, bits_per_sample, bitrate_kbps, channels },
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

/// Localization key for a cloud provider's display name, or `None` for the
/// brand-name providers the UI passes through verbatim (iCloud, Dropbox,
/// OneDrive). `None` provider means local-only. One source of these
/// keys for every platform; the UI resolves the key through its string catalog.
#[uniffi::export]
pub fn bridge_cloud_provider_label_key(provider: Option<BridgeCloudProvider>) -> Option<String> {
    match provider {
        None => Some("core.cloud.local_only".to_string()),
        Some(BridgeCloudProvider::S3) => Some("core.cloud.s3_compatible".to_string()),
        Some(
            BridgeCloudProvider::CloudKit
            | BridgeCloudProvider::Dropbox
            | BridgeCloudProvider::OneDrive,
        ) => None,
    }
}

/// Which byte source a gallery slot is read from — each variant self-contained.
/// `Cover` carries the cover's `BridgeImageRef` (id + version); `ReleaseFile`
/// carries its file id and `EmbeddedPicture` its picture id. The UI passes the whole value to
/// `fetch_release_image` and never inspects it to pick a fetch.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeGallerySource {
    Cover { image: BridgeImageRef },
    ReleaseFile { file_id: String },
    EmbeddedPicture { picture_id: String },
}

mirror_enum! {
    BridgeGallerySource = bae_records::GallerySource,
    from_core: pub(crate) fn,
    into_core: pub fn,
    variants: {
        Cover(image: (BridgeImageRef)),
        ReleaseFile { file_id },
        EmbeddedPicture { picture_id },
    },
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeGalleryItem {
    /// Stable list/ForEach identity only: `"cover"` for the cover slot, else the
    /// release-file id. The fetch id lives in `source`.
    pub id: String,
    pub label: BridgeGalleryLabel,
    /// Which byte source to read this slot from.
    pub source: BridgeGallerySource,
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

#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeRemoteCoverSelection {
    pub image: BridgeRemoteImageSet,
    pub source: BridgeCatalog,
}

/// A catalog image: the original, and the downscaled copies the catalog serves
/// of it. A slot hands the whole set to the image fetch with its pixel size,
/// and core reads the copy that size needs — the UI never picks one.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeRemoteImageSet {
    pub url: String,
    pub downscaled: Vec<BridgeDownscaledCopy>,
}

/// A copy whose longer side is at most `max_edge` pixels.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeDownscaledCopy {
    pub url: String,
    pub max_edge: u32,
}

mirror_struct! {
    BridgeRemoteImageSet = bae_catalogs::remote_image::RemoteImageSet,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    fields: { url, downscaled: (each BridgeDownscaledCopy) },
}

mirror_struct! {
    BridgeDownscaledCopy = bae_catalogs::remote_image::DownscaledCopy,
    from_core: pub(crate) fn,
    into_core: pub(crate) fn,
    fields: { url, max_edge },
}
