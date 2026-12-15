//! Where a candidate stands, as values the tables store and the service,
//! the list and the pane read: the standings table's rows and the change
//! each owner makes to them ([`stored_standing`]), the snapshot a read of
//! them composes ([`snapshots`]), the id of an identify run, and the
//! refusals of the writes that change a candidate's state.

mod metadata_author;
mod refusals;
mod snapshots;
mod stored_standing;

pub use metadata_author::{MetadataAuthor, ProvenanceContradiction};
pub(crate) use refusals::{
    CandidateMoved, CandidateStateRefusal, ImportCommitRefusal, PreparationRefusal,
    TrackEditRefusal,
};
pub(crate) use snapshots::compose;
pub use snapshots::{
    CandidateRuntimeSnapshot, CandidateRuntimeView, IdentificationInFlight, IdentificationRuntime,
    ImportInFlight, SavingAnswer, ShownIdentifyState, ShownState,
};
pub use stored_standing::{Admission, CandidateFiles, SaveFailure};
pub(crate) use stored_standing::{
    IdentificationChange, IdentificationMove, IdentificationStage, StoredIdentification,
    StoredImport, StoredRuntime, StoredStanding,
};

/// One identify run of one candidate. A candidate is identified once at a
/// time, but a run that ends and the run that replaces it report on the
/// same bus under the same key, so a consumer waiting on one of them tells
/// the two apart by this id rather than by the candidate. Ids are handed out
/// in order, so a later run's is the greater.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct IdentifyRunId(u64);

impl IdentifyRunId {
    /// The run's number, as the standings table stores it.
    pub(crate) fn number(self) -> u64 {
        self.0
    }

    /// The run a stored number names.
    pub(crate) fn of_number(number: u64) -> Self {
        Self(number)
    }

    /// A run id for an event a test forges onto the bus, or an extraction a
    /// test starts without the run it normally feeds; nothing a service
    /// allocates collides with it.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn for_test(run: u64) -> Self {
        Self(run)
    }
}
