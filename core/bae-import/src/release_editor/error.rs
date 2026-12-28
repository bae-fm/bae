//! Why a release editor's read, apply or save, or a metadata edit, failed.

use bae_diagnostics::{error_kind, ErrorFields, TypedError};
use bae_store::DbError;

/// Why a release editor's work, or an edit of a release's metadata or
/// pressing, failed. A refusal wrote nothing.
#[derive(Debug, thiserror::Error)]
pub enum ReleaseEditError {
    #[error("Database error: {0}")]
    Database(#[from] DbError),
    /// An import step the edit ran failed: reading a catalog release against
    /// the release's tracks, asking the catalogs, assembling the rows, reading
    /// the files a CUE sheet binds. The import error itself, so every surface
    /// words the refusal it is.
    #[error(transparent)]
    Import(Box<crate::ImportError>),
    /// What the person typed failed its invariants (a blank album title, no
    /// album artist, a blank credit name).
    #[error(transparent)]
    Edit(#[from] bae_types::edit_validation::EditValidationError),
    /// The library holds the release in a shape the editor can't read.
    #[error("Release editor cannot load: {0}")]
    Load(#[from] crate::ReleaseEditLoadError),
    /// The rows an edit leaves the release credit its album to no artist,
    /// which every caller's validation refuses first.
    #[error("release {release_id} metadata carries no album artist")]
    NoAlbumArtist { release_id: String },
    /// The release is not in the library: it was deleted, here or on another
    /// device, before the edit read it.
    #[error("release {release_id} is not in the library")]
    ReleaseMissing { release_id: String },
    /// The album the edit files the release under is not in the library.
    #[error("album {album_id} is not in the library")]
    AlbumMissing { album_id: String },
    /// An edit lays out another number of tracks than the release holds:
    /// tracks came or went after the edit was composed.
    #[error("the release has {release_tracks} tracks, the edit supplies {edit_tracks}")]
    TrackCountChanged { release_tracks: usize, edit_tracks: usize },
    /// A save found the release changed since the editor opened on it.
    #[error("Release '{release_id}' changed since its editor opened")]
    Stale { release_id: String },
    /// The person stopped the save while it looked people up, or the library
    /// closed: nothing was written.
    #[error("the save was stopped before it wrote anything")]
    Stopped,
    /// A save deletes a track that has a rating, a play in the history or a
    /// playlist entry, and the person has not accepted that loss.
    #[error(
        "Saving release '{release_id}' deletes tracks that have ratings, plays or playlist entries"
    )]
    TrackDataWouldBeLost { release_id: String },
    /// A metadata edit found, in its write, the release changed since the
    /// edit read it.
    #[error("Release '{release_id}' changed while it was being edited")]
    ChangedDuringEdit { release_id: String },
    /// The people a write creates or links are not the people bae fetched
    /// the data of before the write: another write changed them meanwhile.
    #[error("the library's people changed while their data was fetched")]
    PeopleChanged,
    /// A write's credits cannot be written as the library stands.
    #[error(transparent)]
    Identity(bae_records::IdentityRefusal),
    /// What a person the write fills is filled with could not be fetched.
    #[error(transparent)]
    PersonLookup(bae_catalogs::person_fill::PersonLookupFailed),
    /// Work the edit ran apart from its caller panicked, or its runtime ended
    /// under it.
    #[error(transparent)]
    Unfinished(#[from] bae_util::task_failure::TaskFailed),
    /// A refused write whose rollback or byte removal failed too.
    #[error("{operation}; cleanup also failed: {cleanup}")]
    Cleanup { operation: Box<ReleaseEditError>, cleanup: Box<ReleaseEditError> },
}

impl TypedError for ReleaseEditError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            ReleaseEditError {
                Database,
                Import,
                Edit,
                Load,
                NoAlbumArtist,
                ReleaseMissing,
                AlbumMissing,
                TrackCountChanged,
                Stale,
                Stopped,
                TrackDataWouldBeLost,
                ChangedDuringEdit,
                PeopleChanged,
                Identity,
                PersonLookup,
                Unfinished,
                Cleanup,
            }
        ));
        match self {
            Self::Database(error) => error.record(fields),
            Self::Import(error) => error.record(fields),
            Self::Edit(error) => error.record(fields),
            Self::Load(error) => error.record(fields),
            Self::Identity(refusal) => refusal.record(fields),
            Self::PersonLookup(failed) => failed.record(fields),
            Self::Unfinished(failed) => failed.record(fields),
            Self::Cleanup { operation, .. } => operation.record(fields),
            Self::NoAlbumArtist { .. }
            | Self::ReleaseMissing { .. }
            | Self::AlbumMissing { .. }
            | Self::TrackCountChanged { .. }
            | Self::Stale { .. }
            | Self::Stopped
            | Self::TrackDataWouldBeLost { .. }
            | Self::ChangedDuringEdit { .. }
            | Self::PeopleChanged => {}
        }
    }
}

impl ReleaseEditError {
    /// The class a surface words this failure in.
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        use bae_diagnostics::UiErrorCategory as C;
        match self {
            Self::Database(error) => bae_diagnostics::database_category(error),
            Self::Import(error) => error.category(),
            Self::Edit(reason) => C::InvalidEdit(*reason),
            // The bridge answers a stopped save as a cancel.
            Self::Load(_) | Self::NoAlbumArtist { .. } | Self::Unfinished(_) | Self::Stopped => {
                C::Internal
            }
            Self::ReleaseMissing { .. }
            | Self::AlbumMissing { .. }
            | Self::TrackCountChanged { .. }
            | Self::ChangedDuringEdit { .. }
            | Self::PeopleChanged
            | Self::Identity(bae_records::IdentityRefusal::PersonGone(_)) => C::ChangedMeanwhile,
            Self::Stale { .. } => C::ReleaseChangedSinceOpened,
            Self::TrackDataWouldBeLost { .. } => C::TrackDataWouldBeLost,
            Self::PersonLookup(failed) => failed.category(),
            Self::Cleanup { operation, .. } => operation.category(),
        }
    }

    /// A write's failure: `refused` words its refusal, and a refused write
    /// whose rollback or byte removal failed too is the refusal with each
    /// failed cleanup after it.
    pub(crate) fn of_write<R>(
        error: bae_store::WriteError<R>,
        refused: &impl Fn(R) -> Self,
    ) -> Self {
        error.fold(&Self::Database, refused, &|operation, cleanup| Self::Cleanup {
            operation: Box::new(operation),
            cleanup: Box::new(cleanup),
        })
    }

    /// The refusal of an edit of `release_id`, which the library no longer
    /// holds.
    pub(crate) fn release_missing(release_id: &str) -> Self {
        Self::ReleaseMissing { release_id: release_id.to_string() }
    }
}

/// A store failure an import step met is the edit's store failure.
impl From<crate::ImportError> for ReleaseEditError {
    fn from(error: crate::ImportError) -> Self {
        match error {
            crate::ImportError::Database(error) => Self::Database(error),
            other => Self::Import(Box::new(other)),
        }
    }
}

/// A catalog session that could not be had failed on the library's own
/// store or keyring, as an import step's would.
impl From<crate::CatalogSessionError> for ReleaseEditError {
    fn from(error: crate::CatalogSessionError) -> Self {
        crate::ImportError::from(error).into()
    }
}

/// What a write's people are filled with could not be had: one person's
/// sources could not give it, or the library could not say who the write
/// creates.
impl From<bae_records::FillFetchError> for ReleaseEditError {
    fn from(error: bae_records::FillFetchError) -> Self {
        match error {
            bae_records::FillFetchError::Person(failed) => Self::PersonLookup(failed),
            bae_records::FillFetchError::Library(error) => error.into(),
        }
    }
}

/// A write's credits that cannot be written as the library stands.
impl From<bae_records::IdentityWriteError> for ReleaseEditError {
    fn from(error: bae_records::IdentityWriteError) -> Self {
        Self::of_write(error, &Self::Identity)
    }
}

/// A bug the store or an import step carried back, which its owner reported
/// as it returned.
impl bae_util::task_failure::ReportedBug for ReleaseEditError {
    fn reported_bug(&self) -> Option<&coven::task::Bug> {
        match self {
            Self::Database(error) => error.reported_bug(),
            Self::Import(error) => error.reported_bug(),
            Self::Cleanup { operation, cleanup } => {
                operation.reported_bug().or_else(|| cleanup.reported_bug())
            }
            _ => None,
        }
    }
}
