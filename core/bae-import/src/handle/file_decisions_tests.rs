//! File decisions: ignoring a CUE sheet, clearing one and binding it again, and
//! a sheet's disc read again redraw the draft over the settled audio, keep each
//! retained track's values, and settle every folder holding the same files. A
//! claimed candidate refuses them, and restating one changes nothing.

use super::*;
use crate::handle::tests::*;
use crate::identification::tests::*;
use bae_catalogs::fake_catalogs::FakeCatalogs;
use bae_catalogs::test_releases::seed_mb_release_with_works;
use bae_identify::signals::DiscIdSignal;
use bae_import_base::test_reads::{count, FileRead};
use bae_util::test_files::TestFolder;
use std::path::PathBuf;

/// Applying a release writes every value into the draft; a file decision
/// after it keeps each retained track's composers, works and stated length,
/// and a track the folder gains has none — no source states anything about
/// it (B2, B5).
#[tokio::test(flavor = "multi_thread")]
async fn a_file_decision_keeps_the_retained_tracks_values_and_gives_a_new_track_none() {
    let (fixture, hash) = three_track_draft().await;
    let applied = stored_draft(&fixture.handle, &hash).await;
    assert_eq!(applied.tracks.len(), 3);
    assert_eq!(
        applied
            .tracks
            .iter()
            .map(|track| (
                track.stated_length_ms,
                track
                    .roles
                    .iter()
                    .map(|role| role.artist.musicbrainz_artist_id.clone())
                    .collect::<Vec<_>>(),
                track.works.clone(),
            ))
            .collect::<Vec<_>>(),
        (1..=3)
            .map(|number| (
                Some(111_000 * number),
                vec![Some(format!("release-with-works-composer-{number}"))],
                vec![format!("release-with-works-work-{number}")],
            ))
            .collect::<Vec<_>>()
    );

    fixture
        .handle
        .set_sheet_place(
            fixture.key.clone(),
            "Disc.cue".to_string(),
            crate::folder_scanner::SheetPlace::Ignored,
        )
        .await
        .unwrap();
    let redrawn = stored_draft(&fixture.handle, &hash).await;
    shut_down(fixture.handle).await;

    assert_eq!(redrawn.tracks.len(), 2);
    assert_eq!(redrawn.tracks[0], applied.tracks[0], "the retained track keeps every value");
    let gained = &redrawn.tracks[1];
    assert!(gained.roles.is_empty());
    assert!(gained.works.is_empty());
    assert_eq!(gained.stated_length_ms, None);
    assert_eq!(
        redrawn
            .works
            .works
            .iter()
            .map(|work| work.musicbrainz_work_id.as_str())
            .collect::<Vec<_>>(),
        ["release-with-works-work-1"],
        "the draft keeps only the works its tracks still perform"
    );
}

/// The pane shows each track's stated length beside its audio's, from the
/// draft: after a file decision the retained row still lists its own, and
/// the gained row lists none.
#[tokio::test(flavor = "multi_thread")]
async fn the_pane_shows_each_tracks_stated_length_after_a_file_decision() {
    let (fixture, _hash) = three_track_draft().await;
    fixture
        .handle
        .set_sheet_place(
            fixture.key.clone(),
            "Disc.cue".to_string(),
            crate::folder_scanner::SheetPlace::Ignored,
        )
        .await
        .unwrap();
    let pane = pane(&fixture.handle, &fixture.key).await;
    shut_down(fixture.handle).await;

    let rows: Vec<_> = pane
        .draft()
        .unwrap()
        .mapping
        .track_sides
        .iter()
        .flatten()
        .flat_map(crate::TrackTableSide::rows)
        .collect();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].listed_length_ms, Some(111_000));
    assert_eq!(rows[1].listed_length_ms, None);
}

/// The disc a candidate's `Disc.cue` is read as, and the file decision
/// revision it stands at.
async fn sheet_disc_of(
    handle: &ImportServiceHandle,
    key: &crate::CandidateKey,
) -> (crate::folder_scanner::SheetPlace, u64) {
    let candidate = handle.get_release_candidate(key).await.unwrap().unwrap();
    let disc = candidate
        .files
        .track_sheets()
        .find(|sheet| sheet.file.relative_path == "Disc.cue")
        .expect("the candidate holds its sheet")
        .place;
    (disc, candidate.file_edit_revision)
}

/// A file decision about one folder is about its files, so it settles every
/// folder holding the same files, and no folder holding others.
#[tokio::test(flavor = "multi_thread")]
async fn a_file_decision_settles_every_folder_holding_the_same_files() {
    let (parts, db, tmp) = setup_test_import().await;
    let tables = crate::tables::ImportTables::new(db);
    let (mut original, original_key, _) = picked_candidate(&tables, &tmp, "Album").await;
    tmp.write(original.path.join("Disc.cue"), SECOND_FILE_IN_TWO);
    original.files = crate::folder_scanner::collect_release_candidate_files_with_scope(
        &original.path,
        original.scope,
        &crate::folder_scanner::StoredCandidateEdits::none(),
    )
    .unwrap();
    let copy = twin_of(&tmp, &original, "Copy");
    let copy_key = crate::CandidateKey::folder(&copy.path);
    let mut other = twin_of(&tmp, &original, "Other");
    let other_key = crate::CandidateKey::folder(&other.path);
    tmp.write(other.path.join("Notes.txt"), "a file the others lack");
    other.files = crate::folder_scanner::collect_release_candidate_files_with_scope(
        &other.path,
        other.scope,
        &crate::folder_scanner::StoredCandidateEdits::none(),
    )
    .unwrap();
    rescan_all_into(&tables, &[original, copy, other]).await;
    let handle = parts.start().await.unwrap();
    let (unsettled, _) = sheet_disc_of(&handle, &other_key).await;

    handle
        .set_sheet_place(
            original_key.clone(),
            "Disc.cue".to_string(),
            crate::folder_scanner::SheetPlace::Ignored,
        )
        .await
        .unwrap();

    for key in [&original_key, &copy_key] {
        assert_eq!(
            sheet_disc_of(&handle, key).await,
            (crate::folder_scanner::SheetPlace::Ignored, 1),
            "{key}"
        );
    }
    assert_eq!(sheet_disc_of(&handle, &other_key).await, (unsettled, 0));
    shut_down(handle).await;
}

/// Ignoring a sheet gives its container back as one track; the audio the
/// decision did not touch keeps the track a person named.
#[tokio::test(flavor = "multi_thread")]
async fn changing_audio_preserves_the_metadata_of_surviving_tracks() {
    let StoredCandidate { handle, candidate, key, tmp: _tmp, .. } =
        stored_candidate_with_sheet(SECOND_FILE_IN_TWO).await;
    let hash = candidate.files.content_hash();
    handle.select_candidate_file_tags(key.clone()).await.unwrap();
    let tracks = track_rows(&pane(&handle, &key).await.draft().unwrap().mapping);
    assert_eq!(tracks.len(), 3);
    let title = crate::TrackChange::Title("Renamed".to_string());
    handle
        .change_candidate_track(&key, tracks[0].id.clone(), tracks[0].file.clone(), title)
        .await
        .unwrap();

    handle
        .set_sheet_place(key, "Disc.cue".to_string(), crate::folder_scanner::SheetPlace::Ignored)
        .await
        .unwrap();

    let preparation =
        crate::tables::preparations::stored_preparation(&handle.services.tables, &hash)
            .await
            .unwrap()
            .expect("the reshaped candidate remains prepared");
    assert_eq!(
        preparation
            .metadata
            .draft
            .tracks
            .iter()
            .map(|track| track.edit.file.clone())
            .collect::<Vec<_>>(),
        ["01 Track.flac", "02 Track.flac"]
            .map(|file_id| crate::AudioFile::Standalone { file_id: file_id.to_string() }),
    );
    assert_eq!(preparation.metadata.draft.tracks[0].edit.title, "Renamed");

    shut_down(handle).await;
}

/// A file decision reads the files' tags as applying them does: a track the
/// folder gains whose tags do not parse states nothing, so its name titles
/// it, and the decision stands.
#[tokio::test(flavor = "multi_thread")]
async fn a_gained_track_whose_tags_do_not_parse_is_titled_by_its_name() {
    let StoredCandidate { mut handle, candidate, key, tmp: _tmp, .. } =
        stored_candidate_with_sheet(SECOND_FILE_IN_TWO).await;
    let hash = candidate.files.content_hash();
    handle.services.file_tags = std::sync::Arc::new(CountingFileTagReader::unparseable(1));

    handle
        .set_sheet_place(key, "Disc.cue".to_string(), crate::folder_scanner::SheetPlace::Ignored)
        .await
        .expect("the decision stands though the gained track's tags do not parse");
    let draft = stored_draft(&handle, &hash).await;
    shut_down(handle).await;

    assert_eq!(
        draft
            .tracks
            .iter()
            .map(|track| (track.edit.file.clone(), track.edit.title.as_str()))
            .collect::<Vec<_>>()[1],
        (crate::AudioFile::Standalone { file_id: "02 Track.flac".to_string() }, "02 Track")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn sheet_decisions_leave_the_draft_drawn_over_the_settled_audio() {
    let StoredCandidate { handle, candidate, key, tmp: _tmp, .. } =
        stored_candidate_with_sheet(SECOND_FILE_IN_TWO).await;
    let hash = candidate.files.content_hash();

    for disc in [
        crate::folder_scanner::SheetPlace::Ignored,
        crate::folder_scanner::SheetPlace::On(bae_types::mediums::MediumSide::first_of(1)),
    ] {
        handle.set_sheet_place(key.clone(), "Disc.cue".to_string(), disc).await.unwrap();
        let settled = handle.get_release_candidate(&key).await.unwrap().unwrap();
        let preparation =
            crate::tables::preparations::stored_preparation(&handle.services.tables, &hash)
                .await
                .unwrap()
                .expect("the candidate remains prepared");
        assert_eq!(
            preparation
                .metadata
                .draft
                .tracks
                .iter()
                .map(|track| track.edit.file.clone())
                .collect::<Vec<_>>(),
            crate::audio_layout::audio_units(&settled.files),
            "{disc:?}"
        );
    }

    shut_down(handle).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn ignoring_a_cue_replaces_its_song_rows_with_whole_audio() {
    let fixture = Fixture::new("cue-audio-replacement").await;
    let dir = fixture.seed_cue_album("Album");
    fixture.scan(1).await;
    let hash = fixture.content_hash(&dir);
    let before = crate::tables::preparations::stored_preparation(&fixture.tables(), &hash)
        .await
        .unwrap()
        .unwrap()
        .metadata
        .draft;
    assert_eq!(before.tracks.len(), 5);
    let unchanged = before
        .tracks
        .iter()
        .filter(|track| matches!(track.edit.file, crate::AudioFile::Standalone { .. }))
        .cloned()
        .collect::<Vec<_>>();

    fixture
        .import
        .set_sheet_place(
            crate::CandidateKey::folder(&dir),
            "Test Album.cue".to_string(),
            crate::folder_scanner::SheetPlace::Ignored,
        )
        .await
        .unwrap();

    let after = crate::tables::preparations::stored_preparation(&fixture.tables(), &hash)
        .await
        .unwrap()
        .unwrap()
        .metadata
        .draft;
    assert_eq!(after.tracks.len(), 3, "one image plus two loose tracks");
    assert_eq!(after.mediums, before.mediums, "the sheet's emptied disc stays");
    assert!(after.tracks.iter().all(|track| track.place.medium.get() == 1));
    assert!(after
        .tracks
        .iter()
        .all(|track| matches!(track.edit.file, crate::AudioFile::Standalone { .. })));
    for track in unchanged {
        assert!(after.tracks.contains(&track), "unaffected tracks retain identity and metadata");
    }
    assert_eq!(after.album_title, before.album_title);
    let image = after
        .tracks
        .iter()
        .find(|track| {
            matches!(&track.edit.file,
                crate::AudioFile::Standalone { file_id } if file_id == "Test Album.flac"
            )
        })
        .unwrap();
    assert!(!image.edit.title.is_empty());
    fixture
        .import
        .set_sheet_place(
            crate::CandidateKey::folder(&dir),
            "Test Album.cue".into(),
            crate::folder_scanner::SheetPlace::On(bae_types::mediums::MediumSide::first_of(2)),
        )
        .await
        .unwrap();
    let restored = crate::tables::preparations::stored_preparation(&fixture.tables(), &hash)
        .await
        .unwrap()
        .unwrap()
        .metadata
        .draft;
    assert_eq!(restored.tracks.len(), 5);
    let slices = restored
        .tracks
        .iter()
        .filter(|track| matches!(track.edit.file, crate::AudioFile::SheetSlice { .. }))
        .collect::<Vec<_>>();
    assert_eq!(slices.len(), 3);
    assert_eq!(slices[0].edit.title, "Track One (Silence)");
    assert_eq!(restored.mediums, before.mediums);
    let places = |draft: &crate::CandidateDraft| {
        draft.tracks.iter().map(|track| track.place).collect::<Vec<_>>()
    };
    assert_eq!(places(&restored), places(&before), "putting the sheet back restores the discs");
    assert!(restored.tracks.iter().all(|track| track.edit.id != image.edit.id));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_claimed_candidate_refuses_sheet_decisions() {
    let fixture = Fixture::new("claimed-file-decisions").await;
    let dir = fixture.seed_cue_album("Album");
    fixture.scan(1).await;
    fixture.archive("mb-claimed-1", "rg-claimed-1", &[500, 500]).await;
    fixture.store_settled_verdict(&dir, "mb-claimed-1", "rg-claimed-1").await;
    let key = crate::CandidateKey::folder(&dir);
    fixture.import.claim_candidate_for_import(&key, "import-1").await;

    for result in [
        fixture
            .import
            .set_sheet_place(
                key.clone(),
                "Test Album.cue".to_string(),
                crate::folder_scanner::SheetPlace::On(bae_types::mediums::MediumSide::first_of(1)),
            )
            .await,
        fixture
            .import
            .set_sheet_binding(
                key.clone(),
                "Test Album.cue".to_string(),
                "Test Album.flac".to_string(),
                Some("Test Album.flac".to_string()),
            )
            .await,
    ] {
        assert!(matches!(result, Err(crate::ImportError::CandidateImportInProgress)));
    }
}

/// Clearing a sheet's binding and then naming its audio again is the ordinary
/// way back from "Describes nothing". The second decision lands like the
/// first: the sheet carves its container again and the pane redraws from it.
#[tokio::test(flavor = "multi_thread")]
async fn a_cleared_sheet_can_be_bound_again() {
    let fixture = Fixture::new("rebind-after-clear").await;
    let dir = fixture.seed_cue_album("Album");
    fixture.scan(1).await;
    fixture.archive("mb-rebind-1", "rg-rebind-1", &[500, 500]).await;
    fixture.store_settled_verdict(&dir, "mb-rebind-1", "rg-rebind-1").await;
    let key = crate::CandidateKey::folder(&dir);

    fixture
        .import
        .set_sheet_binding(
            key.clone(),
            "Test Album.cue".to_string(),
            "Test Album.flac".to_string(),
            None,
        )
        .await
        .unwrap();
    // The release was found while identification ran on its own, and the
    // person's decision ends its identification before a run starts.
    fixture.drain_automatic().await;
    assert!(
        fixture.identified_for(&dir).await.is_none(),
        "the cleared binding left the found release unanswered"
    );
    // The pane's mapping lists the cleared sheet as a row of its own, with
    // its cleared line.
    let unbound = fixture
        .pane(&dir)
        .await
        .expect("the candidate reads back")
        .draft()
        .expect("the candidate holds a draft")
        .mapping
        .files
        .iter()
        .flatten()
        .find_map(|row| match row {
            crate::MappingFileRow::Sheet(sheet) if sheet.sheet_id == "Test Album.cue" => {
                Some(sheet.unbound_references.clone())
            }
            _ => None,
        })
        .expect("the cleared sheet is a row of its own");
    assert!(
        matches!(&unbound, crate::SheetLines::One(cleared) if cleared.bound.is_none()),
        "the cleared line alone plays no audio, got {unbound:?}"
    );

    fixture
        .import
        .set_sheet_binding(
            key.clone(),
            "Test Album.cue".to_string(),
            "Test Album.flac".to_string(),
            Some("Test Album.flac".to_string()),
        )
        .await
        .expect("a cleared sheet binds again");

    let pane = fixture.pane(&dir).await.expect("the candidate reads back");
    let bound = pane
        .candidate
        .files
        .track_sheets()
        .find(|sheet| sheet.file.relative_path == "Test Album.cue")
        .expect("the sheet is still a sheet")
        .binding
        .audio_files()
        .map(|files| files.iter().map(|file| file.file_id.clone()).collect::<Vec<_>>());
    assert_eq!(bound, Some(vec!["Test Album.flac".to_string()]));

    // The draft grew with the slots: three blank tracks for three loose files
    // became the sheet's three entries plus the two loose files, each with a
    // mapping of its own.
    let preparation = crate::tables::preparations::stored_preparation(
        &fixture.tables(),
        &fixture.content_hash(&dir),
    )
    .await
    .unwrap()
    .expect("the rebound candidate is prepared");
    assert_eq!(preparation.metadata.draft.tracks.len(), 5);
}

#[tokio::test(flavor = "multi_thread")]
async fn changing_a_cues_disc_preserves_titles_but_updates_its_group() {
    let fixture = Fixture::new("cue-disc-change").await;
    let dir = fixture.seed_cue_album("Album");
    fixture.scan(1).await;
    let hash = fixture.content_hash(&dir);
    let key = crate::CandidateKey::folder(&dir);
    let before = crate::tables::preparations::stored_preparation(&fixture.tables(), &hash)
        .await
        .unwrap()
        .unwrap()
        .metadata
        .draft;
    fixture
        .import
        .set_sheet_place(
            key,
            "Test Album.cue".into(),
            crate::folder_scanner::SheetPlace::On(bae_types::mediums::MediumSide::first_of(2)),
        )
        .await
        .unwrap();
    let after = crate::tables::preparations::stored_preparation(&fixture.tables(), &hash)
        .await
        .unwrap()
        .unwrap()
        .metadata
        .draft;
    assert_eq!(after.mediums.len(), 2, "the loose audio and the sheet's disc");
    for original in before.tracks {
        let actual = after.tracks.iter().find(|track| track.edit.id == original.edit.id).unwrap();
        assert_eq!(actual.edit.title, original.edit.title);
        assert_eq!(actual.edit.file, original.edit.file);
        if matches!(actual.edit.file, crate::AudioFile::SheetSlice { .. }) {
            // The loose audio, which names no disc, is the first medium;
            // the sheet's slices are the second.
            assert_eq!(actual.place.medium.get(), 2);
        }
    }
}

/// The disc menu and the role picker fire on every selection, including of
/// the item already in force. A decision that re-states what is already true
/// writes nothing — above all it does not clear the stored verdict, which
/// would re-identify a folder whose shape did not change and blank the pane
/// over it.
#[tokio::test(flavor = "multi_thread")]
async fn restating_a_file_decision_changes_nothing() {
    let fixture = Fixture::new("edit-noop").await;
    let dir = fixture.seed_cue_album("Album");
    fixture.scan(1).await;
    fixture.archive("mb-noop-1", "rg-noop-1", &[500, 500]).await;
    fixture.store_settled_verdict(&dir, "mb-noop-1", "rg-noop-1").await;
    let key = crate::CandidateKey::folder(&dir);
    let mut events = fixture.import.every_event();

    // The pop-up already shows the sheet on disc two, after the loose audio's
    // disc, and the sheet already binds its own container.
    fixture
        .import
        .set_sheet_place(
            key.clone(),
            "Test Album.cue".to_string(),
            crate::folder_scanner::SheetPlace::On(bae_types::mediums::MediumSide::first_of(2)),
        )
        .await
        .unwrap();
    fixture
        .import
        .set_sheet_binding(
            key.clone(),
            "Test Album.cue".to_string(),
            "Test Album.flac".to_string(),
            Some("Test Album.flac".to_string()),
        )
        .await
        .unwrap();

    let row = fixture.stored_for(&dir).await.expect("the candidate's row remains");
    assert!(row.identify.is_some(), "a re-stated decision must not clear the stored verdict");
    assert!(
        !drain_events(&mut events).iter().any(|event| matches!(
            event,
            ImportEvent::Scan(ScanEvent::CandidateBindingChanged { .. })
        )),
        "and must not announce a changed candidate"
    );

    // A genuinely different decision still lands and still clears.
    fixture
        .import
        .set_sheet_place(
            key,
            "Test Album.cue".to_string(),
            crate::folder_scanner::SheetPlace::Ignored,
        )
        .await
        .unwrap();
    assert!(
        fixture.stored_for(&dir).await.is_none_or(|row| row.identify.is_none()),
        "a real change clears the verdict as before"
    );
}

impl Fixture {
    /// Copy the whole cue_flac fixture into `<root>/<name>` and return it.
    fn seed_cue_album(&self, name: &str) -> PathBuf {
        let dir = self.root.join(name);
        self.temp.create_folder(&dir);
        for file in [
            "Test Album.cue",
            "Test Album.flac",
            "02 Test Artist - Track Two (White Noise).flac",
            "03 Test Artist - Track Three (Brown Noise).flac",
        ] {
            copy_fixture(
                &self.temp,
                &bae_audio::test_fixtures::cue_flac_dir().join(file),
                &dir.join(file),
            );
        }
        dir
    }
}

/// A file decision rewrites the candidate's file rows, and bae rewrites the
/// audio units stored with them: ignoring the sheet leaves its container one
/// unit.
#[tokio::test(flavor = "multi_thread")]
async fn file_decision_rewrites_the_units_with_the_files() {
    let (fixture, hash) = three_track_draft().await;
    let units = |fixture: &StoredCandidate| {
        let tables = fixture.handle.services.tables.clone();
        let hash = hash.clone();
        async move {
            tables
                .load_units_for_test(&hash)
                .await
                .into_iter()
                .map(|unit| (unit.file_id, unit.slice_index))
                .collect::<Vec<_>>()
        }
    };
    let carved = units(&fixture).await;
    assert_eq!(
        carved.len(),
        3,
        "the sheet splits one file into two units, and the other file stays one unit"
    );

    fixture
        .handle
        .set_sheet_place(
            fixture.key.clone(),
            "Disc.cue".to_string(),
            crate::folder_scanner::SheetPlace::Ignored,
        )
        .await
        .unwrap();
    let whole = units(&fixture).await;
    shut_down(fixture.handle).await;

    assert_eq!(whole.len(), 2, "ignoring the sheet leaves each file one unit");
    assert!(whole.iter().all(|(_, slice)| slice.is_none()), "{whole:?}");
}

/// A sheet's change redraws the draft from the stored reading of the files'
/// tags: it opens no audio file that is as it was read, and opens the one
/// that changed since.
#[tokio::test(flavor = "multi_thread")]
async fn a_sheet_change_opens_only_the_audio_file_that_changed() {
    let StoredCandidate { mut handle, candidate, key, tmp, .. } =
        stored_candidate_with_sheet(SECOND_FILE_IN_TWO).await;
    let reader = std::sync::Arc::new(CountingFileTagReader::immediate());
    handle.services.file_tags = reader.clone();

    handle
        .set_sheet_place(
            key.clone(),
            "Disc.cue".to_string(),
            crate::folder_scanner::SheetPlace::Ignored,
        )
        .await
        .unwrap();
    assert_eq!(reader.read_count(), 0, "the stored reading holds for every file");

    set_modified(
        &tmp,
        &candidate.path.join("01 Track.flac"),
        std::time::SystemTime::now() + std::time::Duration::from_secs(5),
    );
    handle
        .set_sheet_binding(key, "Disc.cue".to_string(), "02 Track.flac".to_string(), None)
        .await
        .unwrap();
    assert_eq!(reader.read_count(), 1, "the changed file alone is opened");
    shut_down(handle).await;
}

/// A watched folder of one release, `Album`, scanned: two songs, a CUE sheet
/// that lays two tracks in the second, a rip log, an AccurateRip report and a
/// text file.
struct ScannedRip {
    handle: ImportServiceHandle,
    key: crate::CandidateKey,
    songs: [PathBuf; 2],
    documents: [(FileRead, PathBuf); 3],
    fakes: FakeCatalogs,
    _tmp: TestFolder,
}

impl ScannedRip {
    async fn new() -> Self {
        let fakes = FakeCatalogs::offline();
        let (parts, db, tmp) =
            setup_test_import_with(fakes.providers(), bae_util::http::Http::for_test()).await;
        let album = tmp.create_folder(tmp.path().join("music").join("Album"));
        let fixture =
            bae_import_base::test_fixtures::fixtures_dir().join("flac/01 Test Track 1.flac");
        for name in ["01 Track.flac", "02 Track.flac"] {
            tmp.copy_fixture(&fixture, album.join(name));
        }
        tmp.write(album.join("Disc.cue"), SECOND_FILE_IN_TWO);
        documents_in(&tmp, &album);
        let root = crate::watched_path::canonical_absolute_root(&tmp.path().join("music")).unwrap();
        crate::tables::ImportTables::new(db).add_watched_import_folder(&root).await.unwrap();
        let handle = parts.start().await.unwrap();
        handle.refresh_watched_folder(root.clone()).await.unwrap();
        let album = root.join("Album");
        Self {
            handle,
            key: crate::CandidateKey::folder(&album),
            songs: ["01 Track.flac", "02 Track.flac"].map(|name| album.join(name)),
            documents: [
                (FileRead::RipLog, album.join("rip.log")),
                (FileRead::AccurateRipReport, album.join("report.accurip")),
                (FileRead::TextFile, album.join("notes.txt")),
            ],
            fakes,
            _tmp: tmp,
        }
    }

    /// The scan alone opened each file.
    fn assert_each_file_opened_once(&self) {
        for song in &self.songs {
            assert_eq!(count(FileRead::SongOpen, song), 1, "{}", song.display());
        }
        for (read, path) in &self.documents {
            assert_eq!(count(*read, path), 1, "{}", path.display());
        }
    }
}

/// A decision about a CUE sheet keeps what the scan read: a run after it opens
/// no file and gets the same clues from the files. Its track titles follow the
/// tracks, which the decision changes.
#[tokio::test(flavor = "multi_thread")]
async fn a_run_after_a_cue_decision_opens_no_file() {
    let rip = ScannedRip::new().await;
    let before = run_signals(&rip.handle, &rip.key).await;

    rip.handle
        .set_sheet_place(
            rip.key.clone(),
            "Disc.cue".to_string(),
            crate::folder_scanner::SheetPlace::Ignored,
        )
        .await
        .unwrap();
    let after = run_signals(&rip.handle, &rip.key).await;

    assert!(matches!(before.disc_id, DiscIdSignal::Computed { .. }), "{:?}", before.disc_id);
    assert_eq!(after.disc_id, before.disc_id);
    assert_eq!(after.text, before.text);
    assert_eq!(after.text_pool, before.text_pool);
    assert_eq!(after.track_titles, ["Track", "Track"]);
    rip.assert_each_file_opened_once();
    shut_down(rip.handle).await;
}

/// A reset to the file metadata keeps what the scan read: a run after it opens
/// no file and gets the same clues.
#[tokio::test(flavor = "multi_thread")]
async fn a_run_after_a_reset_to_file_metadata_opens_no_file() {
    let rip = ScannedRip::new().await;
    let before = run_signals(&rip.handle, &rip.key).await;

    rip.handle.select_candidate_file_tags(rip.key.clone()).await.unwrap();
    let after = run_signals(&rip.handle, &rip.key).await;

    assert_eq!(after, before);
    rip.assert_each_file_opened_once();
    shut_down(rip.handle).await;
}

/// Picking a pressing takes what the log and the report state from the scan.
#[tokio::test(flavor = "multi_thread")]
async fn picking_a_pressing_opens_no_log_and_no_report() {
    let rip = ScannedRip::new().await;
    seed_mb_release_with_works(
        &rip.fakes,
        "release-with-works",
        "release-with-works",
        &["First Track", "Second Track", "Third Track"],
        &[111_000, 222_000, 333_000],
    );

    pick_mb(&rip.handle, &rip.key, "release-with-works").await;

    for (read, path) in &rip.documents {
        assert_eq!(count(*read, path), 1, "{}", path.display());
    }
    shut_down(rip.handle).await;
}
