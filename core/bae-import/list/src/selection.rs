//! The import list's selection: what it holds and what the surface can ask it
//! to do.
//!
//! The surface keeps the keys of the rows the person selected, and passes
//! them to each read and action on them. Core reads what the selected rows
//! hold and offer from their rows' placement and from what is running for
//! each, including rows the list does not show. A bulk action runs over the
//! selected rows the list shows that offer it, which the surface reads.

use bae_import_base::triage::SelectionOffer;
use bae_import_base::CandidateKey;

/// The one selected row, when exactly one is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SingleSelection {
    Candidate {
        key: CandidateKey,
    },
    /// A folder that failed validation.
    InvalidCandidate {
        key: CandidateKey,
    },
}

/// What the selection holds and can be told to do, as it stands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SelectionSummary {
    pub count: u64,
    pub single: Option<SingleSelection>,
    pub offers: Vec<SelectionOffer>,
}
