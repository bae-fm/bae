use super::super::*;
use bae_diagnostics::{ErrorFields, TypedError};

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
    /// translated. `fields` are what a bug's report may say of the error, and
    /// are empty when core has the failure only as text.
    #[error("{category:?}: {detail}")]
    Diagnostic {
        category: BridgeErrorCategory,
        detail: String,
        #[uniffi(default)]
        fields: Vec<BridgeErrorField>,
    },
}

/// One field of a bug's report: its name and its value as text.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeErrorField {
    pub name: String,
    pub value: String,
}

/// An app reports a bug of the bridge's error with the fields core gave it.
impl TypedError for BridgeError {
    fn record(&self, fields: &mut ErrorFields) {
        if let BridgeError::Diagnostic { fields: recorded, .. } = self {
            for field in recorded {
                fields.carry(&field.name, &field.value);
            }
        }
    }
}

impl BridgeErrorField {
    pub fn all_from_core(fields: &ErrorFields) -> Vec<Self> {
        fields.iter().map(|(name, value)| Self { name: name.to_string(), value }).collect()
    }
}

impl BridgeError {
    /// A failure that the caller has only as text: a bug's report has no
    /// field of it.
    pub fn diagnostic(category: BridgeErrorCategory, detail: impl std::fmt::Display) -> Self {
        BridgeError::Diagnostic { category, detail: detail.to_string(), fields: Vec::new() }
    }
    /// A core failure in the class core gave it, `category`.
    pub fn categorized<E: TypedError + ?Sized>(
        category: bae_diagnostics::UiErrorCategory,
        error: &E,
    ) -> Self {
        Self::from_core(bae_diagnostics::UiError::of(category, error))
    }
    /// A core failure in the class `category`, or `DiskFull` when a cause of
    /// it is a full disk, whose detail names a database fault once.
    pub fn of_fault(
        category: bae_diagnostics::UiErrorCategory,
        error: impl DatabaseFault + TypedError,
    ) -> Self {
        let fields = ErrorFields::of(&error);
        Self::from_core(bae_diagnostics::UiError::Diagnostic {
            category: category.unless_full_disk(&fields),
            detail: error.database_fault(),
            fields,
        })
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
        error: impl DatabaseFault + bae_store::database_failure::FailedDatabaseCall + TypedError,
    ) -> Self {
        let category = bae_diagnostics::database_category(&error);
        Self::of_fault(category, error)
    }
    pub fn from_core(error: bae_diagnostics::UiError) -> Self {
        let bae_diagnostics::UiError::Diagnostic { category, detail, fields } = error;
        BridgeError::Diagnostic {
            category: BridgeErrorCategory::from_core(category),
            detail,
            fields: BridgeErrorField::all_from_core(&fields),
        }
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
            panicked @ bae_util::task_failure::TaskFailed::Panicked(_) => {
                Self::categorized(bae_diagnostics::UiErrorCategory::Internal, &panicked)
            }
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
        BridgeError::Diagnostic { category, detail, .. } => {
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

/// A copy that needs a reset and records no storage is a fault of the library's
/// settings; a failed read crosses as the subscription's.
impl From<bae_sync_status::CopyBehindError> for BridgeError {
    fn from(error: bae_sync_status::CopyBehindError) -> Self {
        match error {
            bae_sync_status::CopyBehindError::Read(error) => error.into(),
            error @ bae_sync_status::CopyBehindError::NoStorage => {
                Self::diagnostic(BridgeErrorCategory::Config, error)
            }
        }
    }
}

/// A language tag the names cannot be ordered in is a configuration the
/// caller built wrongly; a failed write crosses as the database's failure.
impl From<bae_records::SortLanguageError> for BridgeError {
    fn from(error: bae_records::SortLanguageError) -> Self {
        match error {
            bae_records::SortLanguageError::Invalid(error) => {
                BridgeError::categorized(bae_diagnostics::UiErrorCategory::Config, &error)
            }
            bae_records::SortLanguageError::Database(error) => error.into(),
        }
    }
}

impl From<bae_preferences::PreferencesError> for BridgeError {
    fn from(error: bae_preferences::PreferencesError) -> Self {
        BridgeError::categorized(error.category(), &error)
    }
}

/// A server's secret that could not be read or stored, in the class core
/// gave it.
impl From<bae_preferences::SecretError> for BridgeError {
    fn from(error: bae_preferences::SecretError) -> Self {
        BridgeError::categorized(error.category(), &error)
    }
}

/// A release editor's failure, in the class core gave it.
#[cfg(desktop)]
impl From<bae_import::ReleaseEditError> for BridgeError {
    fn from(error: bae_import::ReleaseEditError) -> Self {
        BridgeError::of_fault(error.category(), error)
    }
}

/// A transfer, an export or a save that failed, in the class core gave it.
impl From<bae_transfers::TransferError> for BridgeError {
    fn from(error: bae_transfers::TransferError) -> Self {
        BridgeError::of_fault(error.category(), error)
    }
}

/// A library image that could not be read, in the class core gave it.
impl From<bae_records::ImageReadError> for BridgeError {
    fn from(error: bae_records::ImageReadError) -> Self {
        BridgeError::categorized(error.category(), &error)
    }
}

/// A catalog's cover that could not be had, in the class core gave it.
impl From<bae_records::CatalogCoverError> for BridgeError {
    fn from(error: bae_records::CatalogCoverError) -> Self {
        BridgeError::categorized(error.category(), &error)
    }
}

/// A failed read or write of bae's directory, in the class core gave it.
impl From<bae_app_dir::AppDirError> for BridgeError {
    fn from(error: bae_app_dir::AppDirError) -> Self {
        BridgeError::categorized(error.category(), &error)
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
        BridgeError::of_fault(error.category(), error)
    }
}

impl From<coven::StoreCreationError> for BridgeError {
    fn from(error: coven::StoreCreationError) -> Self {
        BridgeError::categorized(bae_diagnostics::creation_category(&error), &error)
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
    variants: { S3, Dropbox, OneDrive, CloudKit, OwnComputer, StorageService },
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
            // A library on a computer or at bae cloud has no sign-in, and its
            // state is never a sign-out.
            BridgeCloudProvider::OwnComputer | BridgeCloudProvider::StorageService => {
                "core.sync.status.signed_out"
            }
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

#[cfg(desktop)]
impl DatabaseFault for bae_import::ReleaseEditError {
    fn database_fault(self) -> String {
        match self {
            Self::Database(error) => error.database_fault(),
            other => other.to_string(),
        }
    }
}

impl DatabaseFault for bae_transfers::TransferError {
    fn database_fault(self) -> String {
        match self {
            Self::Database(error) => error.database_fault(),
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
