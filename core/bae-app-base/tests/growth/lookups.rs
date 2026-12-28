//! What bae keeps of the lookups of a folder to import: the search that the
//! person typed, what they changed in its identification, the picture in its
//! files' tags, and the release of a catalog that it is linked to.

use bae_catalogs::catalog::{Catalog, LookupCatalog};
use bae_catalogs::records::{LookupRef, MetadataRef, PayloadSource};
use bae_catalogs::source_release::{SourceRelease, UnfetchedDocument, UnfetchedReason};
use bae_catalogs::LookupFailure;
use bae_diagnostics::{UiError, UiErrorCategory};
use bae_identify::{LookupChoiceEdit, PressingLink};
use bae_import::folder_scanner::FolderCandidate;
use bae_import::test_searches::typed_query;
use bae_import::test_verdicts::found_release;
use bae_import::{
    CatalogApplyId, CatalogApplyStep, PaneCommand, PaneFailure, ReleaseLink, ReleaseSaveId,
};
use bae_import_tables::test_library as import;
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

/// Search for `candidate` as the person does, with one catalog answering and
/// the other failing, change its identification, fail to import it from its
/// pane, say that linking it to its album waits on a busy MusicBrainz, and read
/// the picture in its tags.
pub(crate) async fn look_up(library: &import::Library, candidate: &FolderCandidate) -> LookedUp {
    let (tables, key) = (library.tables(), candidate.key());
    let sources = LookupCatalog::ALL
        .map(|catalog| CatalogAvailability { catalog, state: SourceAvailability::On });
    let (search, _asked) =
        tables.start_candidate_search(&key, &typed_query(), &sources).await.unwrap();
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
    tables.set_album_link_waiting(&key, true).await.unwrap();
    let modified_at_ns = candidate.files.audio().next().unwrap().version.modified_at_ns;
    let picture = import::read_embedded_cover(&library.db, candidate, modified_at_ns).await;
    LookedUp { search: search.number(), picture: picture.hash }
}

/// The document of the album `group`, which bae failed to read.
pub(crate) fn unfetched(group: &str) -> UnfetchedDocument {
    UnfetchedDocument {
        document: PayloadSource::MusicBrainzReleaseGroup,
        key: group.to_string(),
        reason: UnfetchedReason::Failed,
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

/// Say that a release editor's save waits on a busy MusicBrainz. Returns the id
/// of that save.
pub(crate) async fn wait_save(library: &import::Library) -> String {
    let save = ReleaseSaveId::new(&coven::UuidIds);
    library.tables().set_release_save_waiting(&save, true).await.unwrap();
    save.as_str().to_string()
}
