use super::super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSortDirection {
    Ascending,
    Descending,
}

/// Why a release read from several folders cannot be worked on as it stands,
/// or cannot be made. Each is its own line: what the person does next differs
/// — combine the folders again, separate the release in the way, or wait for
/// a download. The folder and release names ride in the untranslated detail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeGroupingBlock {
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

mirror_enum! {
    BridgeGroupingBlock = bae_diagnostics::GroupingBlockReason,
    from_core: pub fn,
    into_core: pub fn,
    variants: {
        SourceChanged,
        SourceGone,
        FolderFilesTaken,
        FolderFilesContested,
        FolderFilesDownloading,
    },
}

#[cfg(desktop)]
impl From<&bae_import::GroupingBlock> for BridgeError {
    fn from(block: &bae_import::GroupingBlock) -> Self {
        BridgeError::from_core(block.ui_error())
    }
}

/// What a `NotFound` was looking for, so the UI can localize "… not found".
/// Only the bootstrap's missing library is reported this way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeEntityKind {
    Library,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, uniffi::Error)]
pub enum BridgeError {
    /// The user cancelled — the UI shows nothing.
    #[error("cancelled")]
    Cancelled,
    /// The runtime the call ran on is shutting down and dropped it before it
    /// finished: the process is ending. Nothing to show, and nothing a retry
    /// reaches; a reader of a stream ends on it.
    #[error("runtime shutting down")]
    ShuttingDown,
    /// A specific entity was missing. User-facing and keyed; the UI localizes it.
    #[error("not found: {entity:?} {id}")]
    NotFound { entity: BridgeEntityKind, id: String },
    /// A diagnostic failure. The UI shows a generic per-category line; `detail`
    /// is the opaque Rust error chain for logs / a copyable disclosure, never
    /// translated.
    #[error("{category:?}: {detail}")]
    Diagnostic { category: BridgeErrorCategory, detail: String },
}

impl BridgeError {
    pub fn diagnostic(category: BridgeErrorCategory, detail: impl std::fmt::Display) -> Self {
        BridgeError::Diagnostic { category, detail: detail.to_string() }
    }
    /// A core failure in the class core gave it, `category`, with `detail`
    /// as its untranslated text.
    pub fn categorized(
        category: bae_diagnostics::UiErrorCategory,
        detail: impl std::fmt::Display,
    ) -> Self {
        Self::diagnostic(BridgeErrorCategory::from_core(category), detail)
    }
    /// A failed database read or write, carrying the fault alone.
    ///
    /// The layers a database failure crosses on its way up prefix themselves
    /// onto it — `CovenError::Database` and `LibraryError::Database` each
    /// render as "database error: {inner}". No prefix belongs in the detail:
    /// the `Database` category beside it is what says which kind of failure
    /// this is, and each UI renders that as its own localized line. A bare
    /// `DbError` crosses as its own text, through `From<DbError>`. A failure
    /// holding a bug, which its owner reported as it arrived, is shown as
    /// the bug it is, and any other as what the database met: busy,
    /// damaged or refused.
    pub fn database_query(
        error: impl DatabaseFault + bae_util::database_failure::FailedDatabaseCall,
    ) -> Self {
        let category = bae_diagnostics::database_category(&error);
        Self::categorized(category, error.database_fault())
    }
    pub fn config(detail: impl std::fmt::Display) -> Self {
        Self::diagnostic(BridgeErrorCategory::Config, detail)
    }
    pub fn internal(detail: impl std::fmt::Display) -> Self {
        Self::diagnostic(BridgeErrorCategory::Internal, detail)
    }
    /// The error work that did not finish fails with — it panicked, or its
    /// runtime shut down under it — once `reported` has gone to diagnostics
    /// as the bug a panic is.
    pub fn unfinished(reported: bae_util::task_failure::TaskFailed) -> Self {
        match reported {
            bae_util::task_failure::TaskFailed::Shutdown(_) => Self::ShuttingDown,
            panicked @ bae_util::task_failure::TaskFailed::Panicked(_) => Self::internal(panicked),
        }
    }
}

/// Localization key for a `BridgeEntityKind`'s "… not found" line. One source
/// of these keys for every platform.
#[uniffi::export]
pub fn bridge_entity_not_found_key(entity: BridgeEntityKind) -> String {
    match entity {
        BridgeEntityKind::Library => "core.error.not_found.library",
    }
    .to_string()
}

/// An error that carries a database failure behind a prefix of its own.
///
/// Implemented for the two wrappers a failed read crosses on its way to a
/// person, so the detail they are shown names the fault once.
pub trait DatabaseFault {
    fn database_fault(self) -> String;
}

/// The catalog key for an error's user-facing line, or `None` when the error has
/// no line to show.
///
/// A cancellation is the user's own doing and says nothing back to them, so it
/// has no line — and `None` is how that is said. Left to each app, "no line"
/// became `""` on Swift and Kotlin (which then opened a blank error alert,
/// because nothing filters an empty string) and "an internal error occurred" on
/// Windows, which is neither internal nor an error. Whether an error is worth
/// showing is a decision about the error, so it is made once, here.
#[uniffi::export]
pub fn bridge_error_line_key(error: &BridgeError) -> Option<String> {
    match error {
        BridgeError::Cancelled | BridgeError::ShuttingDown => None,
        BridgeError::NotFound { entity, .. } => Some(bridge_entity_not_found_key(*entity)),
        BridgeError::Diagnostic { category, .. } => {
            Some(bridge_error_category_key(category.clone()))
        }
    }
}

/// The detail an error shows under its line, or `None` when it shows the
/// line alone: it has no detail, or its category's line already names the
/// whole fault and the detail would say it again, in English. Core decides
/// per category ([`bae_diagnostics::UiErrorClass::detail_adds_to_line`]), so
/// no app judges which details are worth showing.
#[uniffi::export]
pub fn bridge_error_shown_detail(error: &BridgeError) -> Option<String> {
    match error {
        BridgeError::Cancelled | BridgeError::ShuttingDown | BridgeError::NotFound { .. } => None,
        BridgeError::Diagnostic { category, detail } => {
            category.detail_adds_to_line().then(|| detail.clone())
        }
    }
}

/// Whether making the same call again can get past `error`: core's answer
/// for its category ([`bae_diagnostics::UiErrorCategory::retry_can_help`]),
/// so an app offers *Retry* only then. A cancellation has nothing to get
/// past, and a library that isn't there doesn't appear by asking again.
#[uniffi::export]
pub fn bridge_error_retry_can_help(error: &BridgeError) -> bool {
    match error {
        BridgeError::Cancelled | BridgeError::ShuttingDown | BridgeError::NotFound { .. } => false,
        BridgeError::Diagnostic { category, .. } => category.clone().into_core().retry_can_help(),
    }
}

/// The AirPlay receiver that `error` says refused this device, by the name
/// discovery found it under, or `None` for every other failure: an app titles
/// a cast's failure with the receiver's name only for these.
#[uniffi::export]
pub fn bridge_error_refusing_receiver(error: &BridgeError) -> Option<String> {
    use BridgeErrorCategory as C;
    let BridgeError::Diagnostic { category, .. } = error else {
        return None;
    };
    match category {
        C::AirPlayPairingFailed { receiver }
        | C::AirPlayLockedOut { receiver }
        | C::AirPlayBusy { receiver }
        | C::AirPlayBackOff { receiver, .. }
        | C::AirPlayNotPairing { receiver }
        | C::AirPlayFull { receiver }
        | C::AirPlayUnreachable { receiver }
        | C::AirPlayHomeOnly { receiver }
        | C::AirPlayAdminsOnly { receiver }
        | C::AirPlayOwnerOnly { receiver } => Some(receiver.clone()),
        _ => None,
    }
}

// =========================================================================
// Core <-> Bridge conversions
//
// Convention of both bridge crates — conversions also sit above this banner and
// in bae-bridge's `bridge_utils.rs`: a conversion is an associated function on
// the `Bridge*` type, `BridgeX::from_core(core) -> Self` and
// `BridgeX::into_core(self) -> core::X`. Two exceptions: some `from_core`s take
// extra bridge-only arguments (`BridgeFolderCandidate`), and `LibraryError`
// crosses through a `From` impl.
//
// Record converters exhaustively destructure their core input(s) — no `..` in
// any struct or enum-variant pattern — so a new core field fails the build
// here instead of silently never crossing the bridge. A dropped field is named
// explicitly (`field: _`), with a comment when the drop isn't obvious. Fields of
// external-crate types (coven's `StorageConfig`, …) are exempt — the
// bridge can't police a pinned crate's field list — and stay dotted reads.
// =========================================================================

mirror_enum! {
    /// `Cancelled` and `NotFound` are the bridge's own: core reports a
    /// cancellation through the operation's result rather than as a `UiError`,
    /// and the only missing entity anyone is told about — the library the
    /// bootstrap could not open — is found before a `UiError` exists.
    BridgeError = bae_diagnostics::UiError,
    from_core: pub fn,
    variants: {
        Diagnostic { category: (BridgeErrorCategory), detail },
    },
}

/// A failed config read or write, in the class core gave it: a setting the
/// person can fix, or a write that never finished.
/// A subscription's end is the caller's cancellation; a failed read is a
/// database query's failure.
impl From<bae_store::live_query::LiveQueryError> for BridgeError {
    fn from(error: bae_store::live_query::LiveQueryError) -> Self {
        match error {
            bae_store::live_query::LiveQueryError::Cancelled => Self::Cancelled,
            bae_store::live_query::LiveQueryError::Query(error) => Self::database_query(error),
        }
    }
}

/// A language tag the names cannot be ordered in is a configuration the
/// caller built wrongly; a failed write crosses as the database's failure.
impl From<bae_records::SortLanguageError> for BridgeError {
    fn from(error: bae_records::SortLanguageError) -> Self {
        match error {
            bae_records::SortLanguageError::Invalid(error) => {
                BridgeError::diagnostic(BridgeErrorCategory::Config, error)
            }
            bae_records::SortLanguageError::Database(error) => error.into(),
        }
    }
}

impl From<bae_preferences::PreferencesError> for BridgeError {
    fn from(error: bae_preferences::PreferencesError) -> Self {
        BridgeError::categorized(error.category(), error)
    }
}

/// A server's secret that could not be read or stored, in the class core
/// gave it.
impl From<bae_preferences::SecretError> for BridgeError {
    fn from(error: bae_preferences::SecretError) -> Self {
        BridgeError::categorized(error.category(), error)
    }
}

/// A release editor's failure, in the class core gave it.
#[cfg(desktop)]
impl From<bae_import::ReleaseEditError> for BridgeError {
    fn from(error: bae_import::ReleaseEditError) -> Self {
        let category = error.category();
        let detail = match error {
            bae_import::ReleaseEditError::Database(error) => error.database_fault(),
            error => error.to_string(),
        };
        BridgeError::categorized(category, detail)
    }
}

/// A transfer, an export or a save that failed, in the class core gave it.
impl From<bae_transfers::TransferError> for BridgeError {
    fn from(error: bae_transfers::TransferError) -> Self {
        let category = error.category();
        let detail = match error {
            bae_transfers::TransferError::Database(error) => error.database_fault(),
            error => error.to_string(),
        };
        BridgeError::categorized(category, detail)
    }
}

/// A library image that could not be read, in the class core gave it.
impl From<bae_records::ImageReadError> for BridgeError {
    fn from(error: bae_records::ImageReadError) -> Self {
        BridgeError::categorized(error.category(), error)
    }
}

/// A failed read or write of bae's directory, in the class core gave it.
impl From<bae_app_dir::AppDirError> for BridgeError {
    fn from(error: bae_app_dir::AppDirError) -> Self {
        BridgeError::categorized(error.category(), error)
    }
}

/// An import failure crosses in the class core gave it.
#[cfg(desktop)]
impl From<bae_import::ImportError> for BridgeError {
    fn from(error: bae_import::ImportError) -> Self {
        BridgeError::from_core(error.ui_error())
    }
}

/// An import read's end is the caller's cancellation; its failed read is the
/// import's failure.
#[cfg(desktop)]
impl From<bae_store::live_query::LiveQueryError<bae_import::ImportError>> for BridgeError {
    fn from(error: bae_store::live_query::LiveQueryError<bae_import::ImportError>) -> Self {
        match error {
            bae_store::live_query::LiveQueryError::Cancelled => Self::Cancelled,
            bae_store::live_query::LiveQueryError::Query(error) => error.into(),
        }
    }
}

/// Carry a core `LibraryError`'s diagnostic class across the bridge: the class
/// (keyring vs cloud credentials vs network vs membership vs …) becomes the
/// `BridgeErrorCategory` the UI renders a localized line for; the error chain
/// rides along as opaque diagnostic detail.
impl From<bae_app_base::LibraryError> for BridgeError {
    fn from(error: bae_app_base::LibraryError) -> Self {
        // A sign-in the person dismissed, or a setup they cancelled before
        // its point of no return, which coven undid.
        if matches!(
            error,
            bae_app_base::LibraryError::StorageSetup(
                coven::StorageSetupError::OAuth(coven::OAuthError::Cancelled)
                    | coven::StorageSetupError::Cancelled
            )
        ) {
            return BridgeError::Cancelled;
        }
        let category = error.category();
        BridgeError::categorized(category, error.database_fault())
    }
}

impl From<coven::StoreCreationError> for BridgeError {
    fn from(error: coven::StoreCreationError) -> Self {
        BridgeError::categorized(bae_diagnostics::creation_category(&error), error)
    }
}

#[cfg(desktop)]
impl BridgeCoverSelection {
    pub fn into_core(self) -> bae_import::CoverSelection {
        match self {
            BridgeCoverSelection::ReleaseImage { file_id } => {
                bae_import::CoverSelection::Local(file_id)
            }
            BridgeCoverSelection::RemoteCover { selection } => bae_import::CoverSelection::Remote(
                selection.image.into_core(),
                selection.source.into_core(),
            ),
            BridgeCoverSelection::EmbeddedCover { hash } => {
                bae_import::CoverSelection::Embedded(hash)
            }
        }
    }
}

mirror_enum! {
    BridgeCloudProvider = coven::CloudProvider,
    from_core: pub fn,
    into_core: pub fn,
    variants: { S3, Dropbox, OneDrive, CloudKit },
}

impl BridgeCloudProvider {
    /// The catalog key of the words that say this device is signed out of
    /// the provider, such as "Signed out of Dropbox".
    pub fn signed_out_key(self) -> &'static str {
        match self {
            BridgeCloudProvider::Dropbox => "core.sync.status.signed_out_dropbox",
            BridgeCloudProvider::OneDrive => "core.sync.status.signed_out_onedrive",
            BridgeCloudProvider::CloudKit => "core.sync.status.signed_out_icloud",
            BridgeCloudProvider::S3 => "core.sync.status.signed_out_s3",
        }
    }
}

mirror_enum! {
    BridgeSortDirection = bae_store::SortDirection,
    from_core: pub fn,
    into_core: pub fn,
    variants: { Ascending, Descending },
}

impl DatabaseFault for coven::CovenError {
    fn database_fault(self) -> String {
        match self {
            coven::CovenError::Database(inner) => inner.to_string(),
            other => other.to_string(),
        }
    }
}

impl DatabaseFault for bae_store::DbError {
    fn database_fault(self) -> String {
        match self {
            bae_store::DbError::Coven(error) => match *error {
                coven::CovenError::Database(inner) => inner.to_string(),
                other => other.to_string(),
            },
            other => other.to_string(),
        }
    }
}

impl DatabaseFault for bae_app_base::LibraryError {
    fn database_fault(self) -> String {
        match self {
            bae_app_base::LibraryError::Database(inner) => inner.to_string(),
            other => other.to_string(),
        }
    }
}
