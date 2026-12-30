//! Who wrote a candidate's draft, and which provenance a draft of each author
//! may carry.

use crate::MetadataProvenance;
use bae_diagnostics::kind_only_error;

/// Who wrote the candidate's draft.
///
/// Stored on the draft rather than on its provenance: a person can write a
/// draft read from nowhere — typed in, or cleared — and it is still theirs.
/// Which author a draft can have depends on where it was read from; see
/// [`MetadataAuthor::check_provenance`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum MetadataAuthor {
    /// The blank draft discovery creates when it has no tags to read.
    Nobody,
    /// Discovery, seeding the draft from the folder's own file tags.
    Prefill,
    /// A finished identification run, applying the one pressing it settled
    /// on.
    Identification,
    /// A person: a pick, applying file metadata, a reset, a clear, or any
    /// edit to the draft's fields, tracks or cover.
    Person,
}

impl MetadataAuthor {
    /// `Ok` when a draft written by this author may carry `provenance`.
    ///
    /// Nobody reads a blank draft from anywhere, discovery only ever seeds
    /// from the folder's own tags, and identification only ever concludes a
    /// release. A person may have read the draft from anywhere or nowhere.
    pub fn check_provenance(
        self,
        provenance: Option<&MetadataProvenance>,
    ) -> Result<(), ProvenanceContradiction> {
        match (self, provenance) {
            (Self::Nobody, None)
            | (Self::Prefill, Some(MetadataProvenance::FileMetadata))
            | (Self::Identification, Some(MetadataProvenance::ExternalRelease { .. }))
            | (Self::Person, _) => Ok(()),
            (author, provenance) => {
                Err(ProvenanceContradiction { author, provenance: provenance.cloned() })
            }
        }
    }
}

/// A draft's author that could not have read it from where it says.
#[derive(Debug, thiserror::Error)]
#[error("a draft written by {author:?} cannot be read from {provenance:?}")]
pub struct ProvenanceContradiction {
    pub author: MetadataAuthor,
    pub provenance: Option<MetadataProvenance>,
}

kind_only_error!(name ProvenanceContradiction);
