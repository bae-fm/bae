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
                pictures: AnswerPictures::Unread,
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
    NewImportCandidateVerdict {
        content_hash: hash.to_string(),
        file_edit_revision: 0,
        candidate_key: pane_candidate_key(),
        verdict: sample_verdict(),
        signals: settled_signals(),
        pick: Some(crate::VerdictPick {
            link: release_link("rel-1"),
            metadata: bae_import_base::CandidateMetadataDraft {
                draft: candidate_draft("Picked Album", "Artist"),
                provenance: Some(release_pick("rel-1")),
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
    let row = picking_rel_1(&hash, cover, AnswerPictures::Unread);
    assert!(crate::ImportTables::new(db.clone())
        .store_verdict(&row, &coven::UuidIds)
        .await
        .unwrap());
    (db, tmp, hash)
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
        ..picking_rel_1(&hash, None, AnswerPictures::Unread)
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

/// End the fetch of the pick's cover with the picture of `cover`, a later one
/// of its covers than the first.
async fn end_fetch_with(
    tables: &crate::ImportTables,
    hash: &str,
    cover: &bae_catalogs::remote_image::RemoteCover,
) {
    let fetch = tables.load_pick_cover(hash).await.unwrap().expect("a cover is to fetch");
    let picture = bae_import_base::cover_art::PreparedCover::Remote {
        image: cover.image.clone(),
        source: cover.source.catalog(),
        fetched: bae_catalogs::remote_image::RemoteImage {
            bytes: vec![1, 2, 3],
            content_type: bae_util::content_type::ContentType::Jpeg,
        },
        pick_fetch: Some(bae_import_base::cover_art::PickFetch {
            fetch_id: fetch.fetch_id.clone(),
            entry: cover.clone().into(),
        }),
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
        .store_verdict(&answer(&hash, AnswerPictures::Unread), &coven::UuidIds)
        .await
        .unwrap());
    end_fetch_with(&tables, &hash, &album).await;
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
    row.pick.as_mut().expect("a pick").covers = vec![own.into(), unlisted];
    assert!(tables.store_verdict(&row, &coven::UuidIds).await.unwrap());
    let read = cover_as_read(&tables, &hash).await;

    end_fetch_with(&tables, &hash, &listed).await;
    let persons = bae_import_base::cover_art::PreparedCover::Local("cover.jpg".to_string());
    tables.set_prepared_cover(&pane_candidate_key(), &read, &persons).await.unwrap();

    let stored =
        crate::preparations::stored_preparation(&tables, &hash).await.unwrap().expect("stored");
    assert_eq!(stored.metadata.cover, Some(persons));
}

/// A new identification keeps the fetch of the pick's cover, running or
/// failed, which now starts no import, and leaves the owed check: an answer of
/// its run that picks the same covers fetches them, beside a fetch still
/// running.
#[tokio::test]
async fn a_new_identification_keeps_the_cover_s_fetch_and_stops_its_import() {
    for failed in [false, true] {
        let cover = offered_at("https://img/own");
        let (db, _tmp, hash) = owing_a_check(Some(cover.clone())).await;
        let tables = crate::ImportTables::new(db.clone());
        if failed {
            end_fetch(&tables, &hash, failed_fetch()).await;
        }
        let first = tables.load_pick_cover(&hash).await.unwrap().expect("a cover is stored");
        let files = bae_import_base::candidate_standing::CandidateFiles {
            content_hash: hash.clone(),
            file_edit_revision: 0,
        };
        let admit = bae_import_base::candidate_standing::IdentificationChange::Admit {
            files,
            admission: bae_import_base::candidate_standing::Admission::Requested,
        };
        tables.change_candidate_identifications(vec![(pane_candidate_key(), admit)]).await.unwrap();

        let kept = tables.load_pick_cover(&hash).await.unwrap().expect("the fetch is kept");
        assert_eq!(kept.fetch_id, first.fetch_id, "{failed}");
        assert!(!kept.automatic_import, "{failed}");

        let row = picking_rel_1(&hash, Some(cover), AnswerPictures::Unread);
        assert!(tables.store_verdict(&row, &coven::UuidIds).await.unwrap());

        let fetch = tables.load_pick_cover(&hash).await.unwrap().expect("the cover is to fetch");
        assert!(matches!(fetch.state, crate::PickCoverState::ToFetch { .. }), "{failed}");
        assert_ne!(fetch.fetch_id, first.fetch_id, "{failed}");
        let replaced = if failed { Vec::new() } else { vec![first.fetch_id] };
        assert_eq!(fetch.replaced, replaced, "{failed}");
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

    let row = picking_rel_1(&hash, Some(cover), AnswerPictures::Unread);
    assert!(tables.store_verdict(&row, &coven::UuidIds).await.unwrap());

    assert_eq!(tables.load_pick_cover(&hash).await.unwrap(), None);
}
