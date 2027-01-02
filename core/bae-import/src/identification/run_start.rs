//! The reads a run starts from.

use super::*;

/// What one run of a candidate begins from.
pub(super) struct CandidateRunStart {
    /// What the person decided this candidate's identification asks about.
    pub(super) choices: LookupChoices,
    /// The title to search by when the identifiers name nothing: the person's
    /// words, else the draft's.
    pub(super) title_search: Option<TitleSearch>,
}

/// Read what a run begins from, with the candidate's preparation. The draft
/// comes from the stored rows, because the surface's projection fails for a
/// pick whose documents were cleared.
pub(super) async fn candidate_run_start(
    context: &Context,
    candidate: &FolderCandidate,
) -> Result<CandidateRunStart, crate::ImportError> {
    let content_hash = candidate.files.content_hash();
    let Some(crate::tables::CandidatePreparationRead::Stored(stored)) =
        context.tables.load_candidate_preparation(&content_hash).await?
    else {
        return Err(crate::candidate_standing::CandidateStateRefusal::NoDraft(content_hash).into());
    };
    let draft =
        &base_draft(context, &content_hash, stored.preparation.metadata.draft.clone()).await?;
    let artist = crate::credited_line(&draft.album_person_assignments).plain_text();
    let title_search = match &stored.lookup_choices.search_words {
        Some(words) => TitleSearch::of(&words.album, &words.artist),
        None => TitleSearch::of_draft(&draft.album_title, &artist),
    };
    Ok(CandidateRunStart { choices: stored.lookup_choices, title_search })
}

/// The draft an answer about the files `content_hash` is decided from: the one
/// they had before the pick of an answer that is still to be checked against
/// their pictures, so that the check ends as a run that had read them first
/// would, else `current`, the one they have.
pub(super) async fn base_draft(
    context: &Context,
    content_hash: &str,
    current: crate::CandidateDraft,
) -> Result<crate::CandidateDraft, bae_store::DbError> {
    Ok(match context.tables.load_picture_check(content_hash).await? {
        Some(check) => check.earlier.metadata.draft,
        None => current,
    })
}
