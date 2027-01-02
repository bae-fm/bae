//! What a candidate's identification asks about, changed as the person
//! decides it.

use super::ImportServiceHandle;
use bae_identify::LookupChoiceEdit;

impl ImportServiceHandle {
    /// Make one change to what this candidate's identification asks about, to
    /// the choices stored for it. Where its lookups then ask something else,
    /// the same write puts it on the identification queue as a person's
    /// request. Returns the keys it queued.
    pub(crate) async fn edit_candidate_lookup_choices(
        &self,
        candidate_key: &crate::CandidateKey,
        edit: LookupChoiceEdit,
    ) -> Result<Vec<crate::CandidateKey>, crate::ImportError> {
        self.runtime.edit_lookup_choices(candidate_key, edit).await
    }
}

#[cfg(test)]
#[path = "lookup_choices_tests.rs"]
mod tests;
