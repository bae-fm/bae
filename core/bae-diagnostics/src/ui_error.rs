//! How a failure is told to the person: a category the UI shows one
//! localized line for, and the untranslated detail behind it.

mod class;
mod column;
mod reset;
mod retry;
pub use class::UiErrorClass;
pub use column::{category_column, category_of};

use crate::{ErrorFields, TypedError};
use serde::{Deserialize, Serialize};

/// The kind of diagnostic failure. The UI shows one generic localized line per
/// category; the paired `detail` is the underlying Rust error chain — logged and
/// offered in a copyable disclosure, never translated. Mirrors
/// `BridgeErrorCategory`; the bridge maps one to the other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiErrorCategory {
    /// A database call failed, and made again unchanged it fails the same
    /// way: the database refused it, or the cause names nothing that ends.
    Database,
    /// The database was busy with other work, or what the call read changed
    /// under it: made again, the same call can pass.
    DatabaseBusy,
    /// The library's database file is damaged, or holds a value nothing
    /// here writes: no call passes until this device's copy is replaced.
    DatabaseDamaged,
    /// A write found no space left: on this device's disk, or on the drive
    /// an export writes to. A failure whose causes say so has this category,
    /// whatever operation met it ([`Self::unless_full_disk`]).
    DiskFull,
    Config,
    Internal,
    /// Sync encountered data written by a newer app schema.
    SyncUpdateRequired,
    DeviceResetRequired,
    /// This device, or its person, was removed from the library, or a joined
    /// device's admission was refused, so it was never in the library;
    /// syncing has stopped for good and nothing on this device registers it
    /// again.
    DeviceRemoved,
    /// An import couldn't finish: a file or a picture couldn't be read, or
    /// what it was prepared against changed before its write.
    Import,
    /// Source metadata or artwork could not be parsed or decoded.
    ImportData,
    /// A watched folder's scan failed: bae could not read the folder, or
    /// could not store what it read.
    FolderScan,
    /// A picture given to bae is not an image it can read.
    UnreadablePicture,
    /// A write that looks up a person it creates or links could not get
    /// their data: a source they link could not be reached, or Discogs'
    /// picture of them could not be fetched. The line names the person, by
    /// the name the write gives them.
    PersonLookupFailed {
        person: String,
    },
    /// A catalog, or an archive bae reads its pictures from, did not answer a
    /// lookup, or the service that serves a picture did not give it. The line
    /// names it by `catalog`, its own name, which is the same in every
    /// language, and says which `failure` it was.
    CatalogLookupFailed {
        catalog: String,
        failure: LookupFailure,
    },
    /// A catalog, or an archive bae reads its pictures from, answered with
    /// something bae cannot read, or the service that serves a picture sent
    /// bytes that are no image. The line names it by `catalog`, its own name.
    CatalogAnswerUnreadable {
        catalog: String,
    },
    /// The candidate's import is already running.
    CandidateImportInProgress,
    /// Identification is still answering for the candidate.
    CandidateBeingIdentified,
    /// A lookup needed Discogs, and this device has no Discogs key bae can
    /// use.
    DiscogsKeyMissing,
    /// A search has no usable source in Import settings.
    NoCatalogAsked,
    /// This device already imported a release from the candidate's files.
    FilesAlreadyImported,
    /// The album an import files its release under was deleted after the
    /// import was prepared; the person picks another album, or New album.
    AlbumGone,
    /// A change named a playlist that was deleted, and wrote nothing.
    PlaylistGone,
    /// A change named an entry its playlist no longer holds, and wrote
    /// nothing.
    PlaylistEntryGone,
    /// Text was typed in a label, barcode or track row that is no longer
    /// there, and nothing was written.
    TypedRowGone,
    /// The release's tracks cannot be laid on the audio by their number
    /// (`ImportError::MetadataTrackCount` in bae-import says when); the line
    /// names both counts.
    MetadataTrackCount {
        folder_tracks: u32,
        release_tracks: u32,
    },
    /// Several sets of the release's mediums fit the candidate's audio
    /// equally and read differently; the line names every side and disc of
    /// them by its heading.
    TiedMediums {
        sides: Vec<bae_types::mediums::SideHeading>,
    },
    /// A release editor's save found the release changed since the editor
    /// opened on it (another editor saved it, or another device's edit
    /// arrived) and wrote nothing.
    ReleaseChangedSinceOpened,
    /// A release editor's save deletes a track that has a rating, a play in
    /// the history or a playlist entry, and the person has not accepted that
    /// loss; nothing was written. Saving again accepting the loss writes.
    TrackDataWouldBeLost,
    /// A change acted on something that changed between its read and its
    /// write: a release, album or file it names went, a cover or artist image
    /// it replaces was replaced again, a release picked as its album's primary
    /// moved, an artist it names was deleted or merged, a candidate or the
    /// watched folders moved under it. Nothing was written; asking again acts
    /// on what now stands.
    ChangedMeanwhile,
    /// What the person typed can't be saved; the line says what it needs.
    InvalidEdit(bae_types::edit_validation::EditValidationError),
    /// A folder to watch holds, or lies in, a watched folder; the detail
    /// names both.
    WatchedFolderOverlap,
    /// A save or export names its files by a file name pattern that can't make
    /// a name; nothing was written. The detail says why; Settings holds the
    /// pattern to fix.
    FilenamePatternInvalid,
    /// A release save names its folder by a folder name pattern that can't
    /// make a name; nothing was written.
    FolderPatternInvalid,
    /// A release read from several folders cannot be worked on as it stands,
    /// or cannot be made, for a reason the person can act on.
    GroupingBlocked(GroupingBlockReason),
    Export,
    Save,
    /// Storage failed — in setup, in sync, reading a file — and the line is
    /// coven's exact provider reason, so every UI can tell the person what
    /// happened: the storage is full, this device's clock is off, the provider
    /// refused the credentials, the network is down.
    Storage(coven::StorageFailure),
    StorageCheck {
        check: coven::StorageCheck,
        failure: coven::StorageFailure,
    },
    S3VersioningUnknown(coven::StorageFailure),
    S3VersioningUnsupported(coven::S3BucketVersioning),
    StorageLocationChangeUnsupported,
    /// A cloud provider's sign-in failed (OAuth): the person signs in again.
    Credentials,
    /// The cloud backend or the network to it was unreachable — a transient
    /// transport failure the user retries.
    Network,
    /// The device's OS keyring (secure credential store) couldn't be read or
    /// written — the local secret store, not the cloud.
    Keyring,
    /// The OS keyring refused *right now* — locked session, sleeping display, no
    /// UI session to prompt in. Distinct from `Keyring` because nothing is
    /// broken and nothing is missing: the same read succeeds after unlock, so
    /// the host retries instead of reporting the library as unusable.
    KeyringLocked,
    /// This build of the app was signed without its keychain entitlement
    /// (Apple's errSecMissingEntitlement), so every keychain call fails the
    /// same way. A packaging fault, not the person's keyring or storage:
    /// retrying or unlocking changes nothing until the app is signed with it.
    KeychainEntitlementMissing,
    /// The phone's Block Store already holds the 16 entries Android gives an
    /// app, so the restore code coven saves for the person can't be saved.
    SavedRestoreCodesFull,
    /// The restore code doesn't fit in one Block Store entry, even with the
    /// library's name shortened.
    SavedRestoreCodeTooLarge,
    /// A library-sharing membership operation failed: the membership chain, an
    /// invite, or key rotation across devices.
    Membership,
    /// Cancelling an invite came too late: the inviting device has begun
    /// letting its person in, or the invite has ended (§5.6).
    InviteJoining,
    /// Setting up storage or restoring signed in with an account other than
    /// the one that holds the library's storage, which its member's access
    /// can't move from (§6.4).
    StoreOwnerAccount,
    /// The device playback was sent to (Cast, DLNA) refused a command — a load,
    /// a play, a seek — while the link to it stayed up.
    Renderer,
    /// An AirPlay receiver can't be driven: an AirPlay 1 receiver asks for
    /// device verification or a password, or a receiver offers only audio
    /// encryption the sender doesn't implement.
    AirPlayUnsupported,
    /// An AirPlay receiver refused to pair, for a reason it gave or a reply
    /// that didn't check out. This and the refusals after it carry the
    /// receiver's name as discovery found it, which their lines name.
    AirPlayPairingFailed {
        receiver: String,
    },
    /// An AirPlay receiver saw too many failed pairing attempts and refuses
    /// more until it is reset.
    AirPlayLockedOut {
        receiver: String,
    },
    /// An AirPlay receiver is pairing with another device.
    AirPlayBusy {
        receiver: String,
    },
    /// An AirPlay receiver asks to wait this many seconds before another try.
    AirPlayBackOff {
        receiver: String,
        seconds: u64,
    },
    /// An AirPlay receiver isn't accepting new pairings.
    AirPlayNotPairing {
        receiver: String,
    },
    /// An AirPlay receiver is paired with as many devices as it allows.
    AirPlayFull {
        receiver: String,
    },
    /// An AirPlay receiver couldn't be reached: the connection failed, timed
    /// out, or dropped while pairing.
    AirPlayUnreachable {
        receiver: String,
    },
    /// An AirPlay receiver plays only from people in its home.
    AirPlayHomeOnly {
        receiver: String,
    },
    /// An AirPlay receiver plays only from its home's admins.
    AirPlayAdminsOnly {
        receiver: String,
    },
    /// An AirPlay receiver plays only from the account it is set up with.
    AirPlayOwnerOnly {
        receiver: String,
    },
    /// An AirPlay receiver advertises a setting bae can't read, so how to
    /// connect to it can't be decided.
    AirPlayUnreadableSettings,
    /// The library didn't open because a reset or a restore of this device's
    /// copy stopped partway; only running the call `by` names again finishes
    /// it.
    ReplacementUnfinished(coven::ReplacedBy),
    /// A restore was cancelled after this device registered with the
    /// library, so it can't be taken back: the restore stays unfinished on
    /// this device, and only finishing it goes on.
    RestoreRegistered,
    /// The person's keys were replaced on another of their devices, so a
    /// restore with an older restore code, or a reset of a copy that holds
    /// the replaced keys, can't add this device: only the current recovery
    /// code restores the library.
    MemberKeysReplaced,
    /// A storage setup ended undone with no call there to hear it, such as
    /// one bae stopped partway, or one sync's connection finished and the
    /// library refused: storage isn't set up, and setting it up again is the
    /// way on.
    StorageSetupUndone,
    /// A storage setup past its point of no return is still finishing, so
    /// another can't start until it has.
    StorageSetupFinishing,
    /// The library didn't open because this device is removing it: its
    /// removal stopped partway, and only finishing the removal ends it.
    DeletionUnfinished,
    /// Removing the library needs this device to sign in to its storage
    /// again first, so it can tell the library's other devices it left.
    DeletionSignInRequired,
    /// The cloud provider refused the sign-in this device kept for the
    /// library, even after refreshing it: the call that failed goes on only
    /// once the person signs in to that provider again.
    SignedOut(coven::CloudProvider),
    /// This device holds an unfinished join or restore of the library
    /// `library_id` that can't resume because what it saved can't be read:
    /// the listing of unfinished joins and restores fails on it until it is
    /// discarded from this device.
    UnfinishedInstallationUnreadable {
        library_id: String,
    },
}

/// Why a catalog did not answer a lookup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LookupFailure {
    /// A transport/connection failure that produced no HTTP response
    /// (connection refused, DNS failure, a dropped body).
    Network,
    /// An HTTP error response from the metadata provider. `status` is the
    /// HTTP status code when one was observed.
    Provider { status: Option<u16> },
    /// The request timed out before a response arrived.
    Timeout,
}

/// Why a release read from several folders cannot be worked on as it stands,
/// or cannot be made. Each asks something different of the person: combine
/// the folders again, separate the release in the way, or wait for a
/// download.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupingBlockReason {
    /// A folder the release is read from changed.
    SourceChanged,
    /// A folder the release is read from is gone.
    SourceGone,
    /// The files of the folder its folders sit in go with another release.
    FolderFilesTaken,
    /// More than one release would take the files of the folder its folders
    /// sit in.
    FolderFilesContested,
    /// A download into the folder its folders sit in is still running.
    FolderFilesDownloading,
}

impl UiErrorCategory {
    /// The category of a failure whose causes gave `fields`, met by an
    /// operation that words it `self`: `DiskFull` for a full disk, and `self`
    /// otherwise.
    pub fn unless_full_disk(self, fields: &ErrorFields) -> Self {
        if fields.is_full_disk() {
            Self::DiskFull
        } else {
            self
        }
    }
}

/// A user-facing error carried on a UI event. The locale never crosses the
/// bridge: this is a typed reason plus, for diagnostics, the opaque Rust error
/// chain (`detail`) the UI logs and offers in a copyable disclosure but never
/// translates. The bridge maps this to `BridgeError`, which the macOS renderer
/// turns into a generic per-category line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiError {
    /// A diagnostic failure. The UI shows a generic per-category line; `detail`
    /// is the opaque Rust error chain, never translated, and `fields` are
    /// what a bug's report may say of the error.
    Diagnostic { category: UiErrorCategory, detail: String, fields: ErrorFields },
}

impl UiError {
    /// `error` in the given category, or `DiskFull` when a cause of it is a
    /// full disk: its `Display` text as the opaque,
    /// log-only detail, and the fields a bug's report reads from it. bae's and
    /// coven's errors each print their cause in their own message, so that
    /// text is the whole chain. Walking `source()` instead would print what a
    /// message leaves out on purpose: coven's S3 error keeps the SDK's
    /// unredacted error as its source, with whole URLs and the provider's
    /// reply, which can echo credentials.
    pub fn of<E: TypedError + ?Sized>(category: UiErrorCategory, error: &E) -> Self {
        let fields = ErrorFields::of(error);
        Self::Diagnostic {
            category: category.unless_full_disk(&fields),
            detail: error.to_string(),
            fields,
        }
    }

    /// A failure that core has only as text, in the given category: a bug's
    /// report has no field of it.
    pub fn diagnostic(category: UiErrorCategory, detail: impl std::fmt::Display) -> Self {
        Self::Diagnostic { category, detail: detail.to_string(), fields: ErrorFields::default() }
    }

    /// The same failure, with `detail` as its detail.
    pub fn with_detail(self, detail: impl std::fmt::Display) -> Self {
        let Self::Diagnostic { category, detail: _, fields } = self;
        Self::Diagnostic { category, detail: detail.to_string(), fields }
    }

    /// The same failure, with `context`, such as where it happened, before
    /// its detail.
    pub fn in_context(self, context: impl std::fmt::Display) -> Self {
        let Self::Diagnostic { category, detail, fields } = self;
        Self::Diagnostic { category, detail: format!("{context}: {detail}"), fields }
    }
}

/// A caller's own error, with the category a surface words it in: what a
/// crate gets back from code it calls through a function or trait whose error
/// type it cannot name, such as the opening of a picture's original for a
/// tile cut, or the fetch of a person's picture. A bug's report describes it
/// as it describes the caller's error.
#[derive(Debug)]
pub struct CategorizedError {
    pub category: UiErrorCategory,
    source: Box<dyn DescribedError>,
}

/// An error that a bug's report can describe.
trait DescribedError: std::error::Error + TypedError + Send + Sync {}

impl<E: std::error::Error + TypedError + Send + Sync> DescribedError for E {}

impl TypedError for CategorizedError {
    fn record(&self, fields: &mut ErrorFields) {
        self.source.record(fields);
    }
}

impl CategorizedError {
    pub fn new(
        category: UiErrorCategory,
        source: impl std::error::Error + TypedError + Send + Sync + 'static,
    ) -> Self {
        Self { category, source: Box::new(source) }
    }
}

impl std::fmt::Display for CategorizedError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.source.fmt(f)
    }
}

impl std::error::Error for CategorizedError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.source.as_ref())
    }
}
