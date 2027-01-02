//! The saves of a folder's identification: its run, its answer, the cover of its
//! pick, and what the folder's import then removes.

use crate::lookups;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::records::LookupRef;
use bae_identify::signals::{
    BarcodeSignal, ComputedDiscId, DiscIdSignal, SettledSignals, SourcedValue, TextLine,
    TextOrigin, TextSignal,
};
use bae_identify::{IdentifyState, RunLookups, TerminalVerdict};
use bae_import::test_searches::typed_query;
use bae_import::test_verdicts::found_release;
use bae_import::{CandidateFiles, CandidateKey, IdentifyRunId, SaveFailure};
use bae_import_tables::import_state::tests::{
    every_cell_verdict, fetched, metadata_draft, release_pick, sample_match,
};
use bae_import_tables::test_fixtures::{extracted_signals, triangulating};
use bae_import_tables::test_library as import;
use bae_import_tables::{
    AnswerPictures, ImportClaim, NewImportCandidateVerdict, PickCoverFetch, PickCoverFetched,
};
use bae_preferences::{CatalogAvailability, SourceAvailability};

/// Run the saves on `library`, whose artists are those before `artist`.
pub(crate) async fn save(library: &import::Library, artist: usize) {
    let library = &import::Library::watching(library.db.clone(), "/runs").await;
    let folder = "Album";
    library.write(library.scan(folder)).await;
    ran(library, artist).await;
    answered(library, folder).await;
    decided(library).await;
    decided_while_identified(library, artist).await;
    covered(library).await;
    checked(library, artist).await;
    searched(library).await;
    imported(library, folder).await;
    library.write(library.unwatch()).await;
}

/// Runs that wait on a busy MusicBrainz and then end: one of a folder, which the
/// person cancels, and those of a release of the library.
async fn ran(library: &import::Library, artist: usize) {
    let tables = library.tables();
    let folder = "Running";
    let run = IdentifyRunId::of_number(1_000_000 + artist as u64);
    library.write(library.scan(folder) + library.identifying(folder, "queued")).await;
    let (key, files) = (library.key(folder), library.files(folder));
    tables.take_next_identification(run, vec![key.clone()]).await.unwrap().expect("it waits");
    tables.start_candidate_run(&key, &files, run, &triangulating()).await.unwrap();
    assert!(tables.publish_candidate_run(&key, run, &triangulating(), None).await.unwrap());
    let release = CandidateKey::reidentify("release");
    let runs = [1, 2, 3].map(|next| IdentifyRunId::of_number(run.number() + next));
    for run in runs {
        let signals = extracted_signals();
        tables.publish_release_run(&release, run, &triangulating(), Some(&signals)).await.unwrap();
    }
    for waiting in [true, false] {
        tables.set_candidate_run_musicbrainz_wait(&release, runs[0], waiting).await.unwrap();
    }
    tables.publish_release_run(&release, runs[0], &IdentifyState::Idle, None).await.unwrap();
    tables.cancel_identifications(vec![key, release]).await.unwrap();
    // The next open of the library removes this one.
    let other = CandidateKey::reidentify("other release");
    tables.publish_release_run(&other, runs[1], &triangulating(), None).await.unwrap();
}

/// What bae reads off a folder's files.
fn signals() -> SettledSignals {
    let mut signals = extracted_signals().into_signals();
    let disc =
        |id: &str| ComputedDiscId { disc_id: id.into(), source_file: Some("rip.log".into()) };
    signals.pane.disc_id = DiscIdSignal::Computed { discs: vec![disc("disc-1"), disc("disc-2")] };
    let code = SourcedValue::in_file("012345678905".into(), "back.jpg".into());
    signals.pane.barcode = BarcodeSignal::Settled { codes: vec![code] };
    signals.pane.text = TextSignal::Settled {
        catalogs: vec!["CAT-1".into()],
        free_text: vec!["Album Title".into(), "Artist Name".into()],
    };
    signals.pane.isrcs = vec!["USAAA0000001".into()];
    let line = TextLine { text: "Album Title".into(), origin: TextOrigin::Artwork };
    signals.text_pool = vec![line];
    SettledSignals::of(signals).expect("no signal is still scanning")
}

/// The verdict of a run that found a release which states its barcode, its cover
/// and its albums in the other catalog.
fn described() -> TerminalVerdict {
    let mut verdict = import::verdict("mb-described", None);
    let master = bae_catalogs::records::MetadataRef::new(
        bae_catalogs::catalog::Catalog::Discogs,
        "7".to_string(),
    )
    .unwrap();
    let found = &mut import::findings_of(&mut verdict).matches[0];
    *found = bae_catalogs::search::MetadataResult {
        release_id: "mb-described".into(),
        barcodes: vec!["012345678905".into()],
        links: vec![LookupRef::new(LookupCatalog::Discogs, "77").into()],
        cover_art: Some(super::files::cover("https://covers.test/found")),
        album_links: bae_catalogs::album_links::AlbumLinks::Read(vec![master]),
        ..sample_match()
    };
    verdict
}

/// The folder's identification answering, each time otherwise: the first
/// answer a run's.
async fn answered(library: &import::Library, folder: &str) {
    let candidate = library.candidate(folder);
    let run = IdentifyRunId::of_number(2_500_000);
    library.write(library.identifying(folder, "queued")).await;
    let (key, files) = (candidate.key(), library.files(folder));
    let tables = library.tables();
    tables.take_next_identification(run, vec![key.clone()]).await.unwrap().expect("it waits");
    tables.start_candidate_run(&key, &files, run, &triangulating()).await.unwrap();
    let row = NewImportCandidateVerdict {
        content_hash: candidate.files.content_hash(),
        file_edit_revision: 0,
        candidate_key: candidate.key(),
        verdict: every_cell_verdict(),
        signals: signals(),
        pick: None,
        releases: Vec::new(),
        pictures: AnswerPictures::Read,
    };
    let landed = tables.store_run_verdict(&row, &key, run, &coven::UuidIds).await.unwrap();
    assert!(landed.is_some(), "the run's answer lands");
    for (verdict, signals) in [
        (every_cell_verdict(), signals()),
        (described(), extracted_signals()),
        (every_cell_verdict(), signals()),
    ] {
        let row = NewImportCandidateVerdict {
            content_hash: candidate.files.content_hash(),
            file_edit_revision: 0,
            candidate_key: candidate.key(),
            verdict,
            signals,
            pick: None,
            releases: Vec::new(),
            pictures: AnswerPictures::Read,
        };
        assert!(library.tables().store_verdict(&row, &coven::UuidIds).await.unwrap());
    }
}

/// The person deciding about the files of a folder that has an answer, which
/// removes the answer.
async fn decided(library: &import::Library) {
    let folder = "Decided";
    library.write(library.scan(folder)).await;
    answered(library, folder).await;
    let edits = bae_import::folder_scanner::CandidateFileEdits::default();
    library.write(library.files_decided(&library.candidate(folder), edits)).await;
}

/// The person taking a folder's own file tags while bae identifies it, which
/// ends the identification of each folder with its files and refuses their
/// runs.
async fn decided_while_identified(library: &import::Library, artist: usize) {
    let folder = "Identified";
    library.write(library.scan(folder)).await;
    library.write(library.identifying(folder, "queued")).await;
    let (key, files) = (library.key(folder), library.files(folder));
    let run = IdentifyRunId::of_number(3_000_000 + artist as u64);
    let tables = library.tables();
    tables.take_next_identification(run, vec![key.clone()]).await.unwrap().expect("it waits");
    tables.start_candidate_run(&key, &files, run, &triangulating()).await.unwrap();
    import::read_embedded_cover(&library.db, &library.candidate(folder), 1).await;
}

/// The cover of a folder's pick: the person identifies the folder again before
/// the cover is fetched, then asks to import the folder once it is, which ends
/// that run, and the catalog has no picture at the cover's address. Then the
/// cover still to fetch of a folder whose row can't be read, and of one that the
/// person skips.
async fn covered(library: &import::Library) {
    let tables = library.tables();
    let folder = "Covered";
    library.write(library.scan(folder)).await;
    let candidate = library.candidate(folder);
    let cover = lookups::cover_to_fetch(library, &candidate).await;
    let (hash, key) = (cover.content_hash.as_str(), candidate.key());
    library.write(library.identifying(folder, "queued")).await;
    assert!(tables.ask_import_after_pick_cover(hash, &key, false).await.unwrap().is_some());
    lookups::end_fetch(library, &cover, PickCoverFetched::Nothing).await;

    let unread = lookups::cover_to_fetch(library, &candidate).await;
    tables.end_damaged_pick_cover(&unread.content_hash, &unread.pick.fetch_id).await.unwrap();
    let claim = tables.claim_candidate_import(&key, "import", None).await.unwrap();
    assert!(matches!(claim, ImportClaim::Claimed { .. }), "nothing else imports the folder");
    tables.end_candidate_import(&key, "import").await.unwrap();

    let skipped = "Covered and skipped";
    library.write(library.scan(skipped)).await;
    lookups::cover_to_fetch(library, &library.candidate(skipped)).await;
    library.write(library.skip(skipped)).await;
}

/// A folder linked to a release and answered before its pictures are read,
/// with a pick whose cover is still to fetch, then answered again by a run that
/// reads no release: the check against the pictures agrees. Then an answer
/// whose cover's fetch ends before its check. That check can't reach its folder
/// until a scan ends, then fails, the person retries it, and their skip ends it.
async fn checked(library: &import::Library, artist: usize) {
    let tables = library.tables();
    let folder = "Checked";
    library.write(library.scan(folder)).await;
    let candidate = library.candidate(folder);
    lookups::link(library, &candidate, artist).await;
    let picked = LookupRef::new(LookupCatalog::MusicBrainz, lookups::PICKED);
    let asked = Box::new(RunLookups::that_read(vec![picked]));
    let first = lookups::picked_answer(&candidate, AnswerPictures::Unread(asked));
    assert!(tables.store_verdict(&first, &coven::UuidIds).await.unwrap());
    lookups::owe_check(library, &candidate).await;
    let hash = candidate.files.content_hash();
    let owed = tables.load_picture_check(&hash).await.unwrap().expect("a check is owed");
    let pictures = AnswerPictures::Check { check_id: owed.check_id };
    let answer = lookups::picked_answer(&candidate, pictures);
    let key = candidate.key();
    let landed = tables.store_check_verdict(&answer, &key, &coven::UuidIds).await.unwrap();
    assert!(landed.is_some(), "the check was owed");
    lookups::owe_check(library, &candidate).await;
    let pick = tables.load_pick_cover(&hash).await.unwrap().expect("the pick's cover is to fetch");
    let cover = PickCoverFetch { content_hash: hash, pick };
    lookups::end_fetch(library, &cover, PickCoverFetched::Nothing).await;
    let files = CandidateFiles::of(&candidate);
    let hash = &files.content_hash;
    let owed = tables.load_picture_check(hash).await.unwrap().expect("a check is owed").check_id;
    tables.leave_check_for_a_scan(hash, &owed, None).await.unwrap();
    library.write(library.rescan()).await;
    let failure = SaveFailure::NotWritten { error: "the disk is full".to_string() };
    tables.fail_picture_check(&key, &files, &owed, failure).await.unwrap();
    assert_eq!(tables.ask_identification(&key).await.unwrap(), [key]);
    library.write(library.skip(folder)).await;
}

/// A search that waits on a busy MusicBrainz, whose answers the person no longer
/// asks for, and one of a folder whose files then change.
async fn searched(library: &import::Library) {
    let tables = library.tables();
    let sources = LookupCatalog::ALL
        .map(|catalog| CatalogAvailability { catalog, state: SourceAvailability::On });
    let folder = "Searched";
    library.write(library.scan(folder)).await;
    let key = library.key(folder);
    let (search, _asked) =
        tables.start_candidate_search(&key, &typed_query(), &sources).await.unwrap();
    for busy in [true, false] {
        tables.set_candidate_search_musicbrainz_busy(search, busy).await.unwrap();
    }
    let mut discogs = found_release("77", "7");
    discogs.source = LookupCatalog::Discogs;
    for (catalog, found) in [
        (LookupCatalog::MusicBrainz, found_release(lookups::FOUND, "found-group")),
        (LookupCatalog::Discogs, discogs),
    ] {
        assert!(tables.land_candidate_search(search, catalog, Ok(vec![found])).await.unwrap());
    }
    let mut changed = library.candidate(folder);
    changed.files.files[0].file.version.size += 1;
    library.write(library.store(bae_import::folder_scanner::ScanItem::Valid(changed), None)).await;
}

/// The import of a folder which failed before, and which has an answer and the
/// person's changes to it.
async fn imported(library: &import::Library, folder: &str) {
    let candidate = library.candidate(folder);
    fetched(&library.db, "mb-described").await;
    let pick = release_pick("mb-described");
    library
        .write(
            library.metadata(folder, metadata_draft("Album Title", "Artist Name"), Some(pick))
                + library.valid_draft(folder),
        )
        .await;
    lookups::look_up(library, &candidate).await;
    let found = bae_catalogs::records::LookupRef::new(LookupCatalog::MusicBrainz, lookups::FOUND);
    let links = bae_catalogs::album_links::AlbumLinks::Read(Vec::new());
    let tables = library.tables();
    tables.land_candidate_search_pick(&candidate.key(), &found, links).await.unwrap();
    let rows = library.imported_rows(folder, "2026-01-01T00:00:00Z", "Imported Album");
    library.write(library.import_failed(folder)).await;
    library.write(library.import_of_rows(candidate, rows, Vec::new())).await;
    for catalog in LookupCatalog::ALL {
        tables.switch_search_source_off(catalog).await.unwrap();
    }
}
