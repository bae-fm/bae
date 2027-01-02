//! What bae keeps of the lookups of a folder to import: the search that the
//! person typed, what they changed in its identification, the picture in its
//! files' tags, the release of a catalog that it is linked to, and the cover of
//! the release that its identification picked.

use bae_catalogs::catalog::{Catalog, LookupCatalog};
use bae_catalogs::records::{LookupRef, MetadataRef, PayloadSource};
use bae_catalogs::source_release::{SourceRelease, UnfetchedDocument, UnfetchedReason};
use bae_catalogs::LookupFailure;
use bae_diagnostics::{UiError, UiErrorCategory};
use bae_identify::{LookupChoiceEdit, PressingLink};
use bae_import::candidate_search::SearchRun;
use bae_import::folder_scanner::FolderCandidate;
use bae_import::test_searches::typed_query;
use bae_import::test_verdicts::found_release;
use bae_import::{CatalogApplyId, CatalogApplyStep, PaneCommand, PaneFailure, ReleaseLink};
use bae_import_tables::import_state::tests::concluding;
use bae_import_tables::test_fixtures::extracted_signals;
use bae_import_tables::test_library as import;
use bae_import_tables::test_verdicts::fetched_release;
use bae_import_tables::{
    AnswerPictures, NewImportCandidateVerdict, PickCoverEnd, PickCoverFetch, PickCoverFetched,
};
use bae_preferences::{CatalogAvailability, SourceAvailability};

/// The MusicBrainz release that a search found first.
pub(crate) const FOUND: &str = "mb-found";

/// The MusicBrainz release that folder `number` of those linked to one is
/// linked to.
pub(crate) fn linked_release(number: usize) -> String {
    format!("mb-release-{number}")
}

/// The release group of [`linked_release`] `number`.
pub(crate) fn linked_group(number: usize) -> String {
    format!("mb-group-{number}")
}

/// What [`look_up`] wrote: the number of the search, and the hash of the
/// picture.
pub(crate) struct LookedUp {
    pub(crate) search: i64,
    pub(crate) picture: String,
}

/// Search for `candidate` as the person does, with each catalog still to answer.
pub(crate) async fn search(library: &import::Library, candidate: &FolderCandidate) -> SearchRun {
    let sources = LookupCatalog::ALL
        .map(|catalog| CatalogAvailability { catalog, state: SourceAvailability::On });
    let (tables, key) = (library.tables(), candidate.key());
    let (search, _asked) =
        tables.start_candidate_search(&key, &typed_query(), &sources).await.unwrap();
    search
}

/// Search for `candidate` as the person does, with one catalog answering and
/// the other failing, change its identification, fail to import it from its
/// pane, say that linking it to its album waits on a busy MusicBrainz, and read
/// the picture in its tags.
pub(crate) async fn look_up(library: &import::Library, candidate: &FolderCandidate) -> LookedUp {
    let (tables, key) = (library.tables(), candidate.key());
    let search = search(library, candidate).await;
    let found = vec![found_release(FOUND, "found-group"), found_release("mb-other", "other-group")];
    let failed = Err(LookupFailure::Timeout.into());
    for (catalog, answer) in
        [(LookupCatalog::MusicBrainz, Ok(found)), (LookupCatalog::Discogs, failed)]
    {
        assert!(tables.land_candidate_search(search, catalog, answer).await.unwrap());
    }
    let discount =
        LookupChoiceEdit::SetCatalogDiscounted { number: "CAT 1".to_string(), discounted: true };
    tables.edit_pane_lookup_choices(&key, discount).await.unwrap();
    let failure = PaneFailure {
        command: PaneCommand::Import,
        error: UiError::diagnostic(UiErrorCategory::Internal, "it broke"),
    };
    tables.save_import_pane_failure(&key, Some(failure)).await.unwrap();
    tables.set_album_link_waiting(&key, 1, true).await.unwrap();
    let modified_at_ns = candidate.files.audio().next().unwrap().version.modified_at_ns;
    let picture = import::read_embedded_cover(&library.db, candidate, modified_at_ns).await;
    LookedUp { search: search.number(), picture: picture.hash }
}

/// The document of the album `group`, which bae failed to read.
pub(crate) fn unfetched(group: &str) -> UnfetchedDocument {
    UnfetchedDocument {
        document: PayloadSource::MusicBrainzReleaseGroup,
        key: group.to_string(),
        reason: UnfetchedReason::Failed(bae_catalogs::LookupFailure::Timeout),
    }
}

/// Link `candidate` to [`linked_release`] `number`, which bae read without
/// the documents of its album.
pub(crate) async fn link(library: &import::Library, candidate: &FolderCandidate, number: usize) {
    let tables = library.tables();
    let record = LookupRef::new(LookupCatalog::MusicBrainz, linked_release(number));
    let mut release = SourceRelease::for_test(record.clone());
    release.source_group_id = Some(linked_group(number));
    release.unfetched.push(unfetched(&linked_group(number)));
    let link = ReleaseLink::Pressing(PressingLink { record, partners: Vec::new() });
    tables.replace_link(&candidate.files.content_hash(), Some(&link), &[release]).await.unwrap();
    let master = MetadataRef::new(Catalog::Discogs, (number + 1).to_string()).unwrap();
    tables.replace_group_album_links(vec![(linked_group(number), vec![master])]).await.unwrap();
}

/// The MusicBrainz release that [`cover_to_fetch`]'s identification picks.
pub(crate) const PICKED: &str = "mb-picked";

/// The answer of an identification of `candidate` with a pick whose cover a
/// catalog offers, reached on what `pictures` says of the folder's pictures.
pub(crate) fn picked_answer(
    candidate: &FolderCandidate,
    pictures: AnswerPictures,
) -> NewImportCandidateVerdict {
    let mut verdict = concluding(
        NewImportCandidateVerdict {
            content_hash: candidate.files.content_hash(),
            file_edit_revision: 0,
            candidate_key: candidate.key(),
            verdict: import::verdict(PICKED, None),
            signals: extracted_signals(),
            pick: None,
            releases: vec![fetched_release(PICKED)],
            pictures,
        },
        PICKED,
    );
    let pick = verdict.pick.as_mut().expect("the verdict has a pick");
    pick.covers = vec![crate::saves::cover("https://covers.test/picked")];
    verdict
}

/// Identify `candidate` with a pick whose cover a catalog offers, which is then
/// still to fetch.
pub(crate) async fn cover_to_fetch(
    library: &import::Library,
    candidate: &FolderCandidate,
) -> PickCoverFetch {
    let tables = library.tables();
    let verdict = picked_answer(candidate, AnswerPictures::Read);
    assert!(tables.store_verdict(&verdict, &coven::UuidIds).await.unwrap());
    let content_hash = verdict.content_hash;
    let pick = tables.load_pick_cover(&content_hash).await.unwrap();
    PickCoverFetch { content_hash, pick: pick.expect("the pick's cover is to fetch") }
}

/// Answer `candidate` before reading its pictures, so that it owes a check
/// against them.
pub(crate) async fn owe_check(library: &import::Library, candidate: &FolderCandidate) {
    let verdict = picked_answer(candidate, AnswerPictures::Unread(Box::default()));
    assert!(library.tables().store_verdict(&verdict, &coven::UuidIds).await.unwrap());
}

/// End `cover`'s fetch with `fetched`, after each fetch that it replaced.
pub(crate) async fn end_fetch(
    library: &import::Library,
    cover: &PickCoverFetch,
    fetched: PickCoverFetched,
) {
    let PickCoverFetch { content_hash, pick } = cover;
    let tables = library.tables();
    for replaced in &pick.replaced {
        let nothing = PickCoverFetched::Nothing;
        tables.end_pick_cover_fetch(content_hash, &replaced.fetch_id, nothing).await.unwrap();
    }
    let ended = tables.end_pick_cover_fetch(content_hash, &pick.fetch_id, fetched).await.unwrap();
    assert!(matches!(ended, PickCoverEnd::Stored { ended: Some(_), .. }), "the cover was to fetch");
}

/// Start to read a release of a catalog into a form. Returns the id of that.
pub(crate) async fn start_apply(library: &import::Library) -> String {
    let apply = CatalogApplyId::new(&coven::UuidIds);
    library
        .tables()
        .start_catalog_apply_step(&apply, CatalogApplyStep::ReadingRelease(Catalog::MusicBrainz))
        .await
        .unwrap();
    apply.as_str().to_string()
}
