//! Import's saves: another artist's folders reaching each point of an import,
//! what the person changes in one of them, and passes over the watched folder.

use crate::folders::{self, other_folder};
use crate::lookups;
use bae_catalogs::album_links::AlbumLinks;
use bae_catalogs::catalog::{Catalog, LookupCatalog};
use bae_catalogs::records::{LookupRef, MetadataRef};
use bae_catalogs::test_documents::{discogs_documents, musicbrainz_documents};
use bae_identify::{LookupChoiceEdit, PressingLink};
use bae_import::folder_scan_status::HeldRootScan;
use bae_import::{
    AlbumPick, CandidateMetadataDraft, Credited, FolderReleaseDecision, RawBarcodeEdit,
    RawLabelEdit, ReleaseLink, TrackPersonAssignments,
};
use bae_import_tables::import_state::tests::{
    credit_named, draft_with_roles_and_works, sample_verdict,
};
use bae_import_tables::test_library as import;

/// Run the saves on `library`, whose artists are those before `artist`.
pub(crate) async fn save(library: &import::Library, artist: usize) {
    folders::add_artist(library, artist).await;
    let folder = |number: usize| other_folder(artist * 10 + number);
    // The folder that waits.
    let waits = folder(0);
    identified(library, &waits).await;
    drafted(library, &waits).await;
    looked_up(library, &folder(folders::LOOKED_UP), artist).await;
    decided(library, artist).await;
    waited(library).await;
    scanned(library).await;
    library.write(library.reopened()).await;
}

/// The folder's identification answering, and answering otherwise the next
/// time.
async fn identified(library: &import::Library, folder: &str) {
    let candidate = library.candidate(folder);
    for release in [musicbrainz_documents(), discogs_documents()] {
        let mut release = release.extract().unwrap();
        release.unfetched.push(lookups::unfetched("album"));
        for _ in 0..2 {
            library.tables().save_source_release(&release).await.unwrap();
        }
    }
    import::store_verdict(&library.db, &candidate, sample_verdict()).await;
    import::store_verdict(&library.db, &candidate, sample_verdict()).await;
    import::store_verdict(&library.db, &candidate, import::verdict("mb-other", None)).await;
}

/// The person editing the folder's draft, then taking a catalog's release in
/// its place.
async fn drafted(library: &import::Library, folder: &str) {
    let (tables, key) = (library.tables(), library.key(folder));
    let hash = library.candidate(folder).files.content_hash();
    for title in ["Album Title", "Other Title"] {
        let mut draft = draft_with_roles_and_works(title);
        draft.pressing.labels = vec![RawLabelEdit::stated(0, title.into(), "CAT-1".into())];
        draft.pressing.barcodes = vec![RawBarcodeEdit::stated(0, "012345678905".into())];
        draft.tracks[0].roles[0].artist.name = format!("Artist of {title}");
        draft.tracks[0].edit.person_assignments =
            TrackPersonAssignments::Explicit(vec![Credited::plain(credit_named(title))]);
        let metadata = CandidateMetadataDraft { draft, provenance: None, cover: None };
        let read = import::as_read(&tables, &hash).await;
        tables.apply_source(&read, &key, &metadata, &coven::UuidIds).await.unwrap();
    }
    library
        .write(
            library.draft(folder, "Typed Title")
                + library.credit(
                    folder,
                    ["Typed Artist", "Other Artist"]
                        .map(|name| Credited::plain(credit_named(name)))
                        .to_vec(),
                )
                + library.credited_to(folder, "Person Name")
                + library.valid_draft(folder),
        )
        .await;
    for pick in [AlbumPick::New, AlbumPick::Records] {
        tables.set_candidate_album_pick(&key, pick).await.unwrap();
    }
}

/// The person searching again for a folder that bae looked up, choosing among
/// what it found, and linking the folder otherwise.
async fn looked_up(library: &import::Library, folder: &str, artist: usize) {
    let (tables, key) = (library.tables(), library.key(folder));
    let candidate = library.candidate(folder);
    let search = lookups::look_up(library, &candidate).await.search;
    // Twice, since the second replaces what the first stored of the release.
    for _ in 0..2 {
        lookups::link(library, &candidate, artist).await;
    }
    let run = bae_import::candidate_search::SearchRun::of(search);
    for busy in [true, false] {
        tables.set_candidate_search_musicbrainz_busy(run, busy).await.unwrap();
    }
    let found = LookupRef::new(LookupCatalog::MusicBrainz, lookups::FOUND);
    let master = |id: &str| MetadataRef::new(Catalog::Discogs, id.to_string()).unwrap();
    for links in [vec![master("7")], vec![master("8")]] {
        tables.land_candidate_search_pick(&key, &found, AlbumLinks::Read(links)).await.unwrap();
    }
    for present in [true, false] {
        for edit in [
            LookupChoiceEdit::SetBarcodeExcluded {
                code: "0123456789012".into(),
                excluded: present,
            },
            LookupChoiceEdit::ChooseCatalog { number: "CAT 1".into() },
            LookupChoiceEdit::SetCatalogDiscounted { number: "CAT 1".into(), discounted: present },
        ] {
            tables.edit_pane_lookup_choices(&key, edit).await.unwrap();
        }
    }
    tables.retry_candidate_search(&key).await.unwrap();
    tables.switch_search_source_off(LookupCatalog::Discogs).await.unwrap();
    let partner = LookupRef::new(LookupCatalog::Discogs, "4242");
    let record = LookupRef::new(LookupCatalog::MusicBrainz, "mb-release");
    let linked = ReleaseLink::Pressing(PressingLink { record, partners: vec![partner] });
    let releases =
        [musicbrainz_documents(), discogs_documents()].map(|read| read.extract().unwrap());
    let hash = candidate.files.content_hash();
    // Each link replaces the one before it, an album's a pressing's and back.
    for _ in 0..2 {
        tables.replace_link(&hash, Some(&linked), &releases).await.unwrap();
        library.write(library.linked(folder)).await;
    }
    library.write(library.link(folder, None)).await;
    for waiting in [true, false] {
        tables.set_album_link_waiting(&key, waiting).await.unwrap();
    }
}

/// The person deciding which folders are one release and which wait.
async fn decided(library: &import::Library, artist: usize) {
    let folder = |number: usize| other_folder(artist * 10 + number);
    let grouping = folders::grouping(artist);
    library
        .write(
            library.grouping_skipped(&grouping, true)
                + library.grouping_skipped(&grouping, false)
                + library.separate(&grouping)
                + library.set_skipped(&folder(7), false)
                + library.file_decision(&folder(7))
                + library.reading(
                    &folders::artist_folder(artist),
                    FolderReleaseDecision::KeepAsSeparateReleases,
                ),
        )
        .await;
}

/// Reads that end, as do the waits of an editor's save.
async fn waited(library: &import::Library) {
    let tables = library.tables();
    let apply = bae_import::CatalogApplyId::new(&coven::UuidIds);
    let step = bae_import::CatalogApplyStep::ReadingRelease(Catalog::MusicBrainz);
    tables.start_catalog_apply_step(&apply, step).await.unwrap();
    tables.end_catalog_apply_step(&apply).await.unwrap();
    let save = bae_import::ReleaseSaveId::new(&coven::UuidIds);
    for waiting in [true, false] {
        tables.set_release_save_waiting(&save, waiting).await.unwrap();
    }
    // The next open of the library ends those that ran.
    lookups::start_apply(library).await;
    lookups::wait_save(library).await;
    tables.set_album_link_waiting(&library.key("Album"), true).await.unwrap();
    tables.clear_album_link_waits().await.unwrap();
    tables.clear_catalog_apply_steps().await.unwrap();
    tables.clear_release_save_waits().await.unwrap();
}

/// Passes over a second watched folder: one that finds each folder in it again,
/// one that no longer finds one of them, and one that fails. Then the person
/// stops watching it.
async fn scanned(library: &import::Library) {
    let library = import::Library::watching(library.db.clone(), "/other").await;
    let (tables, root) = (library.tables(), &library.root);
    tables.hold_root_scans([(root.clone(), HeldRootScan::Running)].into()).await.unwrap();
    let folders = ["Album 1", "Album 2", "Album 3"];
    library
        .write(
            library.scan_batch(folders.map(|folder| (folder.to_string(), None)))
                + library.scan_tagged("Tagged", "Album Title", "Artist Name", Some("Track Title"))
                + library.scan_invalid("Album 4", Some(("Album Title", Some("Artist Name"))))
                + library.scan_invalid("Album 4", Some(("Other Title", Some("Artist Name"))))
                + library.finish_pass()
                + library.rescan()
                + library.unscan(folders[0])
                + library.unscan("Album 4"),
        )
        .await;
    for modified_at in [1, 2] {
        let directories = [(library.path(folders[1]), modified_at)];
        tables.record_folder_scan_directories(root, &directories).await.unwrap();
    }
    library.write(library.begin_pass()).await;
    let generation = tables.current_folder_scan_generation(root).await.unwrap().unwrap();
    let error = bae_diagnostics::UiError::diagnostic(
        bae_diagnostics::UiErrorCategory::Internal,
        "it broke",
    );
    tables.finish_folder_scan(root, generation, Some(&error)).await.unwrap().unwrap();
    tables.clear_held_folder_scans().await.unwrap();
    library.write(library.unwatch()).await;
}
