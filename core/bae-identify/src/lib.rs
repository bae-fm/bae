//! The identify pipeline: matches a candidate's [`signals::Signals`]
//! against external metadata. A pure reducer (`state::step`) asks every key
//! in effect — disc ID, ISRCs, barcodes, the catalog numbers picked or
//! confirmed, the album title when the folder's own keys name nothing, and
//! each offered row's pressing on the catalog it has no record of — round
//! after round until nothing new comes into effect, and `combine` ranks what
//! they return. Import's identify service feeds it extraction snapshots and
//! lookup results and publishes each state as an
//! `ImportEvent::IdentifyStateChanged`. [`view`] shapes a state for surfaces,
//! and [`verdict::TerminalVerdict`] is what a terminal state stores.
//!
//! Identification is part of the import pipeline, which only the desktop
//! builds carry: a mobile build compiles this crate empty.
#![cfg(desktop)]

pub mod agreements;
pub mod combine;
pub mod documents;
pub mod fit;
pub(crate) mod look_alike;
pub mod lookup_choices;
pub(crate) mod medium;
mod not_asked;
pub(crate) mod notes;
pub(crate) mod pressing_evidence;
pub mod release_group;
pub mod row_facts;
pub mod shared_album;
pub mod signals;
pub mod state;
pub mod verdict;
pub mod view;

pub use agreements::{Agreements, CandidateText};
#[cfg(any(test, feature = "test-utils"))]
pub use combine::NarrowedOut;
pub use combine::{Findings, NamedNote};
pub use fit::{unattended_pick, Declined, FolderCheck, TracklistFit};
pub use lookup_choices::{ChoiceChange, LookupChoiceEdit, LookupChoices, SearchWords};
pub use medium::MediumConflict;
pub use not_asked::NotAskedReason;
pub use release_group::PressingLink;
pub use shared_album::{AlbumLink, SharedAlbum};
#[cfg(any(test, feature = "test-utils"))]
pub use state::{
    BarcodeProgress, CatalogProgress, DiscLookup, DiscidProgress, IdentifyEvent, IsrcProgress,
    LookupState, ProviderLookup, SearchProgress, ValueLookup,
};
pub use state::{DiscIdAnswer, IdentifyState, RunLookups, TitleSearch};
pub use verdict::{IdentifyFailure, TerminalVerdict};
pub use view::{
    BarcodeStepView, CatalogCandidateView, CatalogStepView, CellCards, ChipLook, ChipState,
    ChipTrailing, CoverFailure, DiscIdRow, DiscIdStepView, FailureLines, FoundDecision,
    IdentifierKind, IdentifyRunView, IdentifyStateView, IsrcStepView, JudgedFindings, LookupStep,
    LookupView, MatchCards, MissingSearch, NoCards, ProviderCell, PublishedRun, RowAgreements,
    RunOutcome, SearchStepView, SignalValueRow, VerdictCards,
};
