//! The check that a stored answer is owed against its folder's pictures, as
//! the writes of a preparation keep it: the earlier state, what ends the
//! check, and what a failure leaves.

use super::*;

/// The draft from before a first answer keeps the picked artists that the
/// library holds when it is read, and leaves out one that has left it.
#[tokio::test]
async fn an_earlier_draft_leaves_out_an_artist_the_library_no_longer_holds() {
    use bae_import_base::{Credited, PersonAssignment};

    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    let tables = crate::ImportTables::new(db.clone());
    fetched(&db, "rel-1").await;
    let (_, hash) = stored_pane_candidate(&db).await;
    let kept = existing_person();
    records.insert_person(&kept).await.unwrap();
    // Credited on one album, so the artist leaves the library with it.
    let gone = bae_records::DbPerson {
        id: bae_util::test_ids::test_uuid("gone-artist"),
        discogs_artist_id: None,
        musicbrainz_artist_id: None,
        ..existing_person()
    };
    records.insert_person(&gone).await.unwrap();
    let album = bae_records::DbAlbum::new_test("Album", &coven::UuidIds);
    let release = bae_records::DbRelease::new_test(
        &album.id,
        &coven::IdSource::new_id(&coven::UuidIds).to_string(),
    );
    records
        .insert_album_with_release_and_tracks(
            &album,
            &[bae_records::DbAlbumPerson::new_test(&album.id, &gone.id)],
            &release,
            &[bae_records::DbReleaseMedium::new_test(&release.id)],
            &[],
            &[],
        )
        .await
        .unwrap();
    let picked = |person: &bae_records::DbPerson| PersonAssignment::picked(person.clone().into());
    PaneControls::of_pane_candidate(&db)
        .set_album_people(&hash, &Credited::plain_list(vec![picked(&kept), picked(&gone)]))
        .await
        .unwrap();
    assert!(tables
        .store_verdict(
            &NewImportCandidateVerdict {
                content_hash: hash.to_string(),
                file_edit_revision: 0,
                candidate_key: pane_candidate_key(),
                verdict: sample_verdict(),
                signals: settled_signals(),
                pick: Some(crate::VerdictPick {
                    link: release_link("rel-1"),
                    metadata: bae_import_base::CandidateMetadataDraft {
                        draft: candidate_draft("Album", "Artist"),
                        provenance: Some(release_pick("rel-1")),
                        cover: None,
                    },
                    covers: Vec::new(),
                }),
                releases: Vec::new(),
                pictures: AnswerPictures::Unread(Box::default()),
            },
            &coven::UuidIds
        )
        .await
        .unwrap());
    bae_records::test_fixtures::delete_release(&records, &release.id).await;

    let owed = tables.load_picture_check(&hash).await.unwrap().expect("a check is owed");
    let artists: Vec<_> = owed
        .earlier
        .metadata
        .draft
        .album_person_assignments
        .into_iter()
        .map(|credited| credited.artist)
        .collect();
    assert_eq!(artists, [picked(&kept)]);
}

/// A verdict of the pane candidate that picks `rel-1` with `cover`, reached
/// without the folder's pictures or with them.
fn picking_rel_1(
    hash: &str,
    cover: Option<bae_catalogs::remote_image::RemoteCover>,
    pictures: AnswerPictures,
) -> NewImportCandidateVerdict {
    picking("rel-1", hash, cover, pictures)
}

/// A verdict of the pane candidate that picks `release_id` with `cover`.
fn picking(
    release_id: &str,
    hash: &str,
    cover: Option<bae_catalogs::remote_image::RemoteCover>,
    pictures: AnswerPictures,
) -> NewImportCandidateVerdict {
    NewImportCandidateVerdict {
        content_hash: hash.to_string(),
        file_edit_revision: 0,
        candidate_key: pane_candidate_key(),
        verdict: sample_verdict(),
        signals: settled_signals(),
        pick: Some(crate::VerdictPick {
            link: release_link(release_id),
            metadata: bae_import_base::CandidateMetadataDraft {
                draft: candidate_draft("Picked Album", "Artist"),
                provenance: Some(release_pick(release_id)),
                cover: None,
            },
            covers: cover.into_iter().map(Into::into).collect(),
        }),
        releases: Vec::new(),
        pictures,
    }
}

/// The pane candidate with a stored answer that owes a check.
async fn owing_a_check(
    cover: Option<bae_catalogs::remote_image::RemoteCover>,
) -> (bae_store::Store, bae_util::test_files::TestFolder, String) {
    let (db, tmp) = empty_db(crate::TEST_SCHEMA).await;
    fetched(&db, "rel-1").await;
    let (_, hash) = stored_pane_candidate(&db).await;
    let row = picking_rel_1(&hash, cover, AnswerPictures::Unread(Box::default()));
    assert!(crate::ImportTables::new(db.clone())
        .store_verdict(&row, &coven::UuidIds)
        .await
        .unwrap());
    (db, tmp, hash)
}

/// A later answer that owes the check again keeps the releases its run read,
/// and no longer those that only the replaced answer's run read.
#[tokio::test]
async fn an_answer_that_replaces_the_owed_one_keeps_its_own_releases() {
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    for release in ["rel-1", "rel-2", "rel-3"] {
        fetched(&db, release).await;
    }
    let (_, hash) = stored_pane_candidate(&db).await;
    let tables = crate::ImportTables::new(db.clone());
    let read = |release: &str| {
        bae_catalogs::records::LookupRef::new(
            bae_catalogs::catalog::LookupCatalog::MusicBrainz,
            release,
        )
    };

    for release in ["rel-2", "rel-3"] {
        let asked = bae_identify::RunLookups::that_read(vec![read(release)]);
        let row = picking_rel_1(&hash, None, AnswerPictures::Unread(Box::new(asked)));
        assert!(tables.store_verdict(&row, &coven::UuidIds).await.unwrap());
    }

    assert!(tables.source_release(&read("rel-2")).await.unwrap().is_none());
    assert!(tables.source_release(&read("rel-3")).await.unwrap().is_some());
}

/// A later answer reached without the pictures that picks nothing goes back to
/// the earlier state, so that no Import takes the release that the folder no
/// longer matches. The check stays owed over that state.
#[tokio::test]
async fn an_unread_answer_with_no_pick_goes_back_to_the_earlier_state() {
    let (db, _tmp, hash) = owing_a_check(None).await;
    let tables = crate::ImportTables::new(db.clone());
    let owed = tables.load_picture_check(&hash).await.unwrap().expect("a check is owed");

    let none = NewImportCandidateVerdict {
        pick: None,
        ..picking_rel_1(&hash, None, AnswerPictures::Unread(Box::default()))
    };
    assert!(tables.store_verdict(&none, &coven::UuidIds).await.unwrap());

    let still = tables.load_picture_check(&hash).await.unwrap().expect("a check is owed");
    assert_eq!(still.earlier, owed.earlier);
    assert_eq!(still.pick, None);
    let stored = crate::preparations::stored_preparation(&tables, &hash)
        .await
        .unwrap()
        .expect("the candidate is prepared");
    assert_eq!(stored.metadata, owed.earlier.metadata);
    assert_eq!(stored.author, owed.earlier.author);
    assert_eq!(stored.link, owed.earlier.link);
}

/// bae's own failure answers nothing about the folder: the owed check, the
/// draft and the unread pictures stay.
#[tokio::test]
async fn bae_s_own_failure_leaves_the_owed_check() {
    let (db, _tmp, hash) = owing_a_check(None).await;
    let tables = crate::ImportTables::new(db.clone());
    let owed = tables.load_picture_check(&hash).await.unwrap().expect("a check is owed");

    let failure = bae_catalogs::InternalFailure { detail: "the disk is full".to_string() };
    let broke = NewImportCandidateVerdict {
        verdict: TerminalVerdict::Error { failure },
        pick: None,
        ..picking_rel_1(&hash, None, AnswerPictures::Read)
    };
    assert!(tables.store_verdict(&broke, &coven::UuidIds).await.unwrap());

    let still = tables.load_picture_check(&hash).await.unwrap().expect("the check stays owed");
    assert_eq!(still.earlier, owed.earlier);
    assert!(!tables.pictures_read(&hash).await.unwrap());
    assert_eq!(
        tables.load_import_candidate_pane_rows(&hash).await.unwrap().draft.album_title,
        "Picked Album"
    );
}

/// The pane candidate with picture clues stored, then bae's own failure with
/// `signals`, reached as `pictures` says: whether its signals still have what
/// the pictures say.
async fn pictures_read_after_a_failure(
    signals: bae_identify::signals::SettledSignals,
    pictures: AnswerPictures,
) -> bool {
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let (_, hash) = stored_pane_candidate(&db).await;
    let tables = crate::ImportTables::new(db.clone());
    tables.plant_picture_clues(&hash, settled_signals()).await.unwrap();

    let failure = bae_catalogs::InternalFailure { detail: "the disk is full".to_string() };
    let broke = NewImportCandidateVerdict {
        verdict: TerminalVerdict::Error { failure },
        signals,
        pick: None,
        ..picking_rel_1(&hash, None, pictures)
    };
    assert!(tables.store_verdict(&broke, &coven::UuidIds).await.unwrap());
    tables.pictures_read(&hash).await.unwrap()
}

/// bae's own failure reached without the pictures stores signals that have
/// nothing of what they say, so the next check reads them.
#[tokio::test]
async fn a_failure_reached_without_the_pictures_leaves_them_to_read() {
    let unread = AnswerPictures::Unread(Box::default());
    assert!(!pictures_read_after_a_failure(settled_signals(), unread).await);
}

/// Signals that bae failed to read have nothing of what the pictures say.
#[tokio::test]
async fn signals_bae_failed_to_read_leave_the_pictures_to_read() {
    use bae_identify::signals::{BarcodeSignal, SettledSignals};

    let failure = bae_catalogs::InternalFailure { detail: "the disk is full".to_string() };
    let mut signals = settled_signals().into_signals();
    signals.pane.barcode = BarcodeSignal::Failed { failure };
    let signals = SettledSignals::of(signals).expect("no signal is still scanning");
    assert!(!pictures_read_after_a_failure(signals, AnswerPictures::Read).await);
}

/// A check's failure shows only while the check is owed: an edit that ended it
/// leaves no failed identification behind.
#[tokio::test]
async fn a_failed_check_that_a_decision_ended_is_not_recorded() {
    for edited in [false, true] {
        let (db, _tmp, hash) = owing_a_check(None).await;
        let tables = crate::ImportTables::new(db.clone());
        let owed = tables.load_picture_check(&hash).await.unwrap().expect("a check is owed");
        if edited {
            PaneControls::of_pane_candidate(&db)
                .type_field(&hash, CandidateEditField::AlbumTitle, "Person's title")
                .await
                .unwrap();
        }

        let files = bae_import_base::candidate_standing::CandidateFiles {
            content_hash: hash.clone(),
            file_edit_revision: 0,
        };
        let failure = bae_import_base::candidate_standing::SaveFailure::NotWritten {
            error: "the disk is full".to_string(),
        };
        tables
            .fail_picture_check(&pane_candidate_key(), &files, Some(owed.check_id), failure)
            .await
            .unwrap();

        let standing = tables.load_candidate_standing(&pane_candidate_key()).await.unwrap();
        assert_eq!(standing.identification.is_some(), !edited, "edited: {edited}");
    }
}

/// A person's retry of a pick's cover while its answer is still to be checked
/// held back no import, so the check's write leaves the fetch to decide it.
#[tokio::test]
async fn a_cover_retried_before_its_check_ended_may_still_import() {
    let cover = bae_catalogs::remote_image::RemoteCover {
        image: bae_catalogs::remote_image::RemoteImageSet::with_copies(
            "https://img/front".to_owned(),
            Vec::new(),
        ),
        label: bae_catalogs::remote_image::CoverLabel::Lead { release_group: false },
        source: bae_catalogs::remote_image::CoverService::Discogs {
            page: url::Url::parse("https://www.discogs.com/release/1").unwrap(),
        },
        standing: bae_catalogs::remote_image::CoverStanding::Stated,
    };
    let (db, _tmp, hash) = owing_a_check(Some(cover.clone())).await;
    let tables = crate::ImportTables::new(db.clone());
    let fetch = tables.load_pick_cover(&hash).await.unwrap().expect("a cover is to fetch");
    let failed = bae_diagnostics::UiError::of(
        bae_diagnostics::UiErrorCategory::FolderScan,
        &std::io::Error::other("no answer"),
    );
    tables
        .end_pick_cover_fetch(
            &hash,
            &fetch.fetch_id,
            crate::PickCoverFetched::Failed { error: failed, catalog: None },
        )
        .await
        .unwrap();
    tables
        .retry_pick_cover(&hash, &pane_candidate_key(), "retry".to_string())
        .await
        .unwrap()
        .expect("the failed cover is to fetch again");

    let owed = tables.load_picture_check(&hash).await.unwrap().expect("a check is owed");
    let check =
        picking_rel_1(&hash, Some(cover), AnswerPictures::Check { check_id: owed.check_id });
    tables
        .store_check_verdict(&check, &pane_candidate_key(), &coven::UuidIds)
        .await
        .unwrap()
        .expect("the check lands");

    let pick = tables.load_pick_cover(&hash).await.unwrap().expect("the cover is still to fetch");
    assert!(pick.automatic_import);
    assert_eq!(pick.state, crate::PickCoverState::ToFetch { import_asked: false });
}

/// A picture a catalog offers at `url`.
fn offered_at(url: &str) -> bae_catalogs::remote_image::RemoteCover {
    bae_catalogs::remote_image::RemoteCover {
        image: bae_catalogs::remote_image::RemoteImageSet::original(url.to_owned()),
        label: bae_catalogs::remote_image::CoverLabel::Lead { release_group: false },
        source: bae_catalogs::remote_image::CoverService::MusicBrainz,
        standing: bae_catalogs::remote_image::CoverStanding::Unstated,
    }
}

/// End the fetch of the pick's cover with the picture of `cover`, which the
/// entry `entry` of its list gave.
async fn end_fetch_with(
    tables: &crate::ImportTables,
    hash: &str,
    entry: bae_catalogs::remote_image::CoverEntry,
    cover: &bae_catalogs::remote_image::RemoteCover,
) {
    let fetch = tables.load_pick_cover(hash).await.unwrap().expect("a cover is to fetch");
    let picture = crate::PickPicture {
        entry,
        image: cover.image.clone(),
        source: cover.source.catalog(),
        fetched: bae_catalogs::remote_image::RemoteImage {
            bytes: vec![1, 2, 3],
            content_type: bae_util::content_type::ContentType::Jpeg,
        },
    };
    tables
        .end_pick_cover_fetch(hash, &fetch.fetch_id, crate::PickCoverFetched::Image(picture))
        .await
        .unwrap();
}

/// End the fetch of the pick's cover with `fetched`.
async fn end_fetch(tables: &crate::ImportTables, hash: &str, fetched: crate::PickCoverFetched) {
    let fetch = tables.load_pick_cover(hash).await.unwrap().expect("a cover is to fetch");
    tables.end_pick_cover_fetch(hash, &fetch.fetch_id, fetched).await.unwrap();
}

/// A fetch that failed at MusicBrainz's cover.
fn failed_fetch() -> crate::PickCoverFetched {
    crate::PickCoverFetched::Failed {
        error: bae_diagnostics::UiError::Diagnostic {
            category: bae_diagnostics::UiErrorCategory::Internal,
            detail: "the download failed".to_string(),
            fields: Default::default(),
        },
        catalog: Some(bae_catalogs::catalog::Catalog::MusicBrainz),
    }
}

/// A check compares the covers its answer offers with those of the answer it
/// is owed for, and not with the draft's, which came from a later one of them:
/// the cover, the revision and the fetches stay as they are.
#[tokio::test]
async fn a_check_of_the_same_covers_leaves_the_fetched_one_alone() {
    let (own, album) = (offered_at("https://img/own"), offered_at("https://img/album"));
    let answer = |hash: &str, pictures| {
        let mut row = picking_rel_1(hash, None, pictures);
        row.pick.as_mut().expect("a pick").covers = vec![own.clone().into(), album.clone().into()];
        row
    };
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    fetched(&db, "rel-1").await;
    let (_, hash) = stored_pane_candidate(&db).await;
    let tables = crate::ImportTables::new(db.clone());
    assert!(tables
        .store_verdict(&answer(&hash, AnswerPictures::Unread(Box::default())), &coven::UuidIds)
        .await
        .unwrap());
    end_fetch_with(&tables, &hash, album.clone().into(), &album).await;
    let before =
        crate::preparations::stored_preparation(&tables, &hash).await.unwrap().expect("stored");

    let owed = tables.load_picture_check(&hash).await.unwrap().expect("a check is owed");
    let check = answer(&hash, AnswerPictures::Check { check_id: owed.check_id });
    tables
        .store_check_verdict(&check, &pane_candidate_key(), &coven::UuidIds)
        .await
        .unwrap()
        .expect("the check lands");

    let after =
        crate::preparations::stored_preparation(&tables, &hash).await.unwrap().expect("stored");
    assert_eq!(after.metadata, before.metadata);
    assert_eq!(after.metadata_revision, before.metadata_revision);
    assert_eq!(tables.load_pick_cover(&hash).await.unwrap(), None);
}

/// A person picks a cover while the pick's fetch runs, and the fetch puts a
/// picture of discogs.com's list in the draft first, at an address that the
/// pick's covers don't name: the person read the cover of that fetch, so their
/// pick replaces it.
#[tokio::test]
async fn a_cover_picked_while_the_fetch_runs_replaces_what_the_fetch_brought() {
    let own = offered_at("https://img/own");
    let unlisted = bae_catalogs::remote_image::CoverEntry::UnlistedDiscogs(
        bae_catalogs::musicbrainz::DiscogsPage::Release("100".to_string()),
    );
    let listed = bae_catalogs::remote_image::RemoteCover {
        source: bae_catalogs::remote_image::CoverService::Discogs {
            page: "https://www.discogs.com/release/100".parse().expect("an address"),
        },
        ..offered_at("https://img/discogs")
    };
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    fetched(&db, "rel-1").await;
    let (_, hash) = stored_pane_candidate(&db).await;
    let tables = crate::ImportTables::new(db.clone());
    let mut row = picking_rel_1(&hash, None, AnswerPictures::Read);
    row.pick.as_mut().expect("a pick").covers = vec![own.into(), unlisted.clone()];
    assert!(tables.store_verdict(&row, &coven::UuidIds).await.unwrap());
    let read = cover_as_read(&tables, &hash).await;

    end_fetch_with(&tables, &hash, unlisted, &listed).await;
    let brought =
        crate::preparations::stored_preparation(&tables, &hash).await.unwrap().expect("stored");
    assert!(brought.metadata.cover.is_some());
    let persons = bae_import_base::cover_art::PreparedCover::Local("cover.jpg".to_string());
    tables.set_prepared_cover(&pane_candidate_key(), &read, &persons).await.unwrap();

    let stored =
        crate::preparations::stored_preparation(&tables, &hash).await.unwrap().expect("stored");
    assert_eq!(stored.metadata.cover, Some(persons));
}

/// Admit a new identification of the pane candidate's files.
async fn admit(tables: &crate::ImportTables, hash: &str) {
    let files = bae_import_base::candidate_standing::CandidateFiles {
        content_hash: hash.to_string(),
        file_edit_revision: 0,
    };
    let admit = bae_import_base::candidate_standing::IdentificationChange::Admit {
        files,
        admission: bae_import_base::candidate_standing::Admission::Requested,
    };
    tables.change_candidate_identifications(vec![(pane_candidate_key(), admit)]).await.unwrap();
}

/// A pick's cover is stored, running or failed; a new identification is
/// admitted, and its answer picks the same covers. Gives the fetch from before
/// the admission and the one that the answer stored.
async fn picked_again_by_a_later_run(failed: bool) -> (crate::PickCover, crate::PickCover) {
    let cover = offered_at("https://img/own");
    let (db, _tmp, hash) = owing_a_check(Some(cover.clone())).await;
    let tables = crate::ImportTables::new(db.clone());
    if failed {
        end_fetch(&tables, &hash, failed_fetch()).await;
    }
    let first = tables.load_pick_cover(&hash).await.unwrap().expect("a cover is stored");
    admit(&tables, &hash).await;

    let kept = tables.load_pick_cover(&hash).await.unwrap().expect("the fetch is kept");
    assert_eq!(kept.fetch_id, first.fetch_id);
    assert!(!kept.automatic_import);

    let row = picking_rel_1(&hash, Some(cover), AnswerPictures::Unread(Box::default()));
    assert!(tables.store_verdict(&row, &coven::UuidIds).await.unwrap());

    let fetch = tables.load_pick_cover(&hash).await.unwrap().expect("the cover is to fetch");
    assert!(matches!(fetch.state, crate::PickCoverState::ToFetch { .. }));
    assert_ne!(fetch.fetch_id, first.fetch_id);
    (first, fetch)
}

/// A new identification keeps the running fetch of the pick's cover, which now
/// starts no import: an answer of its run that picks the same covers fetches
/// them beside that fetch.
#[tokio::test]
async fn a_new_identification_keeps_the_running_fetch_of_a_cover_and_stops_its_import() {
    let (first, fetch) = picked_again_by_a_later_run(false).await;
    let replaced = crate::ReplacedPickFetch { fetch_id: first.fetch_id, covers: first.covers };
    assert_eq!(fetch.replaced, [replaced]);
}

/// A new identification keeps the failed fetch of the pick's cover: an answer
/// of its run that picks the same covers fetches them again.
#[tokio::test]
async fn a_new_identification_keeps_the_failed_fetch_of_a_cover_and_stops_its_import() {
    let (_, fetch) = picked_again_by_a_later_run(true).await;
    assert_eq!(fetch.replaced, []);
}

/// A later run holds back the import of the first pick's cover. When the run
/// ends storing no answer, the check of that pick's answer keeps the covers,
/// and its final answer lets the running fetch import again.
#[tokio::test]
async fn a_check_after_a_later_run_lets_the_fetch_import_again() {
    let cover = offered_at("https://img/own");
    let (db, _tmp, hash) = owing_a_check(Some(cover.clone())).await;
    let tables = crate::ImportTables::new(db.clone());
    admit(&tables, &hash).await;
    let withdraw = bae_import_base::candidate_standing::IdentificationChange::Withdraw;
    tables.change_candidate_identifications(vec![(pane_candidate_key(), withdraw)]).await.unwrap();

    let owed = tables.load_picture_check(&hash).await.unwrap().expect("a check is owed");
    let check =
        picking_rel_1(&hash, Some(cover), AnswerPictures::Check { check_id: owed.check_id });
    tables
        .store_check_verdict(&check, &pane_candidate_key(), &coven::UuidIds)
        .await
        .unwrap()
        .expect("the check lands");

    let pick = tables.load_pick_cover(&hash).await.unwrap().expect("the cover is still to fetch");
    assert!(pick.automatic_import);
}

/// Store the answer of the check that `hash` owes, which picks nothing.
async fn check_picking_nothing(tables: &crate::ImportTables, hash: &str) {
    let owed = tables.load_picture_check(hash).await.unwrap().expect("a check is owed");
    let check = NewImportCandidateVerdict {
        pick: None,
        ..picking_rel_1(hash, None, AnswerPictures::Check { check_id: owed.check_id })
    };
    tables
        .store_check_verdict(&check, &pane_candidate_key(), &coven::UuidIds)
        .await
        .unwrap()
        .expect("the check lands");
}

/// A check that picks nothing goes back to a state that was still to get the
/// cover of its pick, or had failed to, after another answer's pick replaced
/// that fetch: the fetch is stored again, over the person's edit of that state.
#[tokio::test]
async fn a_check_with_no_pick_stores_the_earlier_pick_s_fetch_again() {
    for failed in [false, true] {
        let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
        fetched(&db, "rel-1").await;
        fetched(&db, "rel-2").await;
        let (_, hash) = stored_pane_candidate(&db).await;
        let tables = crate::ImportTables::new(db.clone());
        let first = offered_at("https://img/first");
        let answer = picking_rel_1(&hash, Some(first), AnswerPictures::Read);
        assert!(tables.store_verdict(&answer, &coven::UuidIds).await.unwrap());
        if failed {
            end_fetch(&tables, &hash, failed_fetch()).await;
        }
        let was = tables.load_pick_cover(&hash).await.unwrap().expect("a cover is stored");
        PaneControls::of_pane_candidate(&db)
            .type_field(&hash, CandidateEditField::AlbumTitle, "Person's title")
            .await
            .unwrap();
        let second = offered_at("https://img/second");
        let answer = picking("rel-2", &hash, Some(second), AnswerPictures::Unread(Box::default()));
        assert!(tables.store_verdict(&answer, &coven::UuidIds).await.unwrap());
        let replaced_by = tables.load_pick_cover(&hash).await.unwrap().expect("a cover is stored");

        check_picking_nothing(&tables, &hash).await;

        let again = tables.load_pick_cover(&hash).await.unwrap().expect("a cover is stored");
        assert_eq!(again.covers, was.covers, "{failed}");
        assert_eq!(again.state, was.state, "{failed}");
        assert!(!again.automatic_import, "{failed}");
        assert_ne!(again.fetch_id, was.fetch_id, "{failed}");
        assert_ne!(again.fetch_id, replaced_by.fetch_id, "{failed}");
        assert_eq!(
            tables.load_import_candidate_pane_rows(&hash).await.unwrap().draft.album_title,
            "Person's title",
            "{failed}"
        );
    }
}

/// A check that picks nothing goes back to a state with the person's cover,
/// over the picture of a later pick and over the fetch of it.
#[tokio::test]
async fn a_check_with_no_pick_goes_back_to_the_person_s_cover() {
    for arrived in [true, false] {
        let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
        fetched(&db, "rel-1").await;
        fetched(&db, "rel-2").await;
        let (_, hash) = stored_pane_candidate(&db).await;
        let tables = crate::ImportTables::new(db.clone());
        let persons = bae_import_base::cover_art::PreparedCover::Local("cover.jpg".to_string());
        PaneControls::of_pane_candidate(&db).choose_cover(&hash, &persons).await.unwrap();
        let first = offered_at("https://img/first");
        let answer = picking_rel_1(&hash, Some(first), AnswerPictures::Unread(Box::default()));
        assert!(tables.store_verdict(&answer, &coven::UuidIds).await.unwrap());
        let second = offered_at("https://img/second");
        let answer =
            picking("rel-2", &hash, Some(second.clone()), AnswerPictures::Unread(Box::default()));
        assert!(tables.store_verdict(&answer, &coven::UuidIds).await.unwrap());
        if arrived {
            end_fetch_with(&tables, &hash, second.clone().into(), &second).await;
        }

        check_picking_nothing(&tables, &hash).await;

        let stored =
            crate::preparations::stored_preparation(&tables, &hash).await.unwrap().expect("stored");
        assert_eq!(stored.metadata.cover, Some(persons), "{arrived}");
        assert_eq!(tables.load_pick_cover(&hash).await.unwrap(), None, "{arrived}");
    }
}

/// A fetch that ended with no picture is over: an answer that picks the same
/// covers starts no other.
#[tokio::test]
async fn covers_whose_fetch_found_no_picture_are_not_fetched_again() {
    let cover = offered_at("https://img/own");
    let (db, _tmp, hash) = owing_a_check(Some(cover.clone())).await;
    let tables = crate::ImportTables::new(db.clone());
    end_fetch(&tables, &hash, crate::PickCoverFetched::Nothing).await;

    let row = picking_rel_1(&hash, Some(cover), AnswerPictures::Unread(Box::default()));
    assert!(tables.store_verdict(&row, &coven::UuidIds).await.unwrap());

    assert_eq!(tables.load_pick_cover(&hash).await.unwrap(), None);
}

/// An answer without a pick that changes no pick keeps the fetch of the pick's
/// cover: one with no check owed, and bae's own failure with a check owed.
#[tokio::test]
async fn an_answer_that_leaves_the_pick_keeps_the_fetch_of_its_cover() {
    for owed in [false, true] {
        let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
        fetched(&db, "rel-1").await;
        let (_, hash) = stored_pane_candidate(&db).await;
        let tables = crate::ImportTables::new(db.clone());
        let pictures =
            if owed { AnswerPictures::Unread(Box::default()) } else { AnswerPictures::Read };
        let answer = picking_rel_1(&hash, Some(offered_at("https://img/own")), pictures.clone());
        assert!(tables.store_verdict(&answer, &coven::UuidIds).await.unwrap());
        let was = tables.load_pick_cover(&hash).await.unwrap().expect("a cover is stored");

        let verdict = if owed {
            let failure = bae_catalogs::InternalFailure { detail: "the disk is full".to_string() };
            TerminalVerdict::Error { failure }
        } else {
            sample_verdict()
        };
        let later = NewImportCandidateVerdict {
            verdict,
            pick: None,
            ..picking_rel_1(&hash, None, pictures)
        };
        assert!(tables.store_verdict(&later, &coven::UuidIds).await.unwrap());

        let still = tables.load_pick_cover(&hash).await.unwrap().expect("a cover is stored");
        assert_eq!(still.fetch_id, was.fetch_id, "owed: {owed}");
    }
}

/// The queue keeps the rest of a job waiting once its run ends without
/// answering them. A candidate whose identification an Import ended stays
/// ended, and the Import stays asked.
#[tokio::test]
async fn keeping_a_job_waiting_leaves_a_candidate_that_an_import_ended() {
    let (db, _tmp, hash) = owing_a_check(Some(offered_at("https://img/own"))).await;
    let tables = crate::ImportTables::new(db.clone());
    admit(&tables, &hash).await;
    let asked =
        tables.ask_import_after_pick_cover(&hash, &pane_candidate_key(), false).await.unwrap();
    assert_eq!(asked, Some(vec![pane_candidate_key()]));

    let requeue = bae_import_base::candidate_standing::IdentificationChange::Requeue {
        admission: bae_import_base::candidate_standing::Admission::Requested,
    };
    tables.change_candidate_identifications(vec![(pane_candidate_key(), requeue)]).await.unwrap();

    let standing = tables.load_candidate_standing(&pane_candidate_key()).await.unwrap();
    assert_eq!(standing.identification, None);
    let pick = tables.load_pick_cover(&hash).await.unwrap().expect("a cover is to fetch");
    assert_eq!(pick.state, crate::PickCoverState::ToFetch { import_asked: true });
}
