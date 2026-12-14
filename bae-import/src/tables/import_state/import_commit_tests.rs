//! An import's commit: the release's rows, written in the transaction that
//! checks the candidate still is what the import was prepared from. The row
//! reads as importing until that write.

use super::*;
use crate::identification::tests::*;
use bae_records::test_fixtures::{
    ALBUM_A, PERSON_ALBUM, PERSON_COMPOSER, RELEASE_A, RELEASE_ROLE_A, TRACK_A, TRACK_ROLE_A,
    TRACK_WORK_A, WORK_A,
};
use bae_store::test_fixtures::temp_db;
use bae_types::credit_role::{
    CreditRole, CreditRoleKind, CreditedAs, QualifierKind, RoleQualifier,
};
use bae_util::content_type::ContentType;
use bae_util::test_channels::HANG_GUARD;

fn scanned_flac() -> crate::folder_scanner::ScannedAudio {
    crate::folder_scanner::ScannedAudio {
        content_type: ContentType::Flac,
        container: bae_util::audio_container::AudioContainer::Flac,
        duration_ms: 1_000,
        format: bae_types::audio_format::AudioFormat {
            codec: "FLAC".to_string(),
            sample_rate_hz: 44_100,
            bits_per_sample: Some(16),
            bitrate_kbps: None,
            channels: 2,
        },
    }
}

/// A named artist with no external ids and no sort name.
fn test_person(id: &str, name: &str, now: time::UtcDateTime) -> DbPerson {
    DbPerson {
        id: id.to_string(),
        name: name.to_string(),
        sort_name: None,
        discogs_artist_id: None,
        musicbrainz_artist_id: None,
        created_at: now,
    }
}

/// A 2026 album; its credits are the import's rows.
fn test_album(id: &str, title: &str, now: time::UtcDateTime) -> DbAlbum {
    DbAlbum {
        id: id.to_string(),
        title: title.to_string(),
        year: Some(2026),
        is_compilation: false,
        created_at: now,
    }
}

/// A local release read from file tags, pressed on CD in 2026.
fn test_release(id: &str, album_id: &str, now: time::UtcDateTime) -> DbRelease {
    DbRelease {
        id: id.to_string(),
        album_id: album_id.to_string(),
        release_name: None,
        pressing: bae_types::pressing::Pressing {
            typed: bae_types::pressing::TypedPressing {
                year: Some(2026),
                labels: Vec::new(),
                barcodes: Vec::new(),
            },
            facts: bae_types::pressing::made_of(bae_types::pressing::Medium::Cd, 1),
        },

        source_folder_name: None,
        album_loudness_lufs: None,
        album_peak_linear: None,
        created_at: now,
    }
}

/// Track one, side one, one second long.
fn test_track(id: &str, release_id: &str, title: &str, now: time::UtcDateTime) -> DbTrack {
    DbTrack {
        id: id.to_string(),
        release_id: release_id.to_string(),
        title: title.to_string(),
        medium_id: bae_records::first_medium_id(release_id),
        side: std::num::NonZeroU8::MIN,
        track_number: std::num::NonZeroU32::MIN,
        duration_ms: 1000,
        stated_length_ms: None,
        created_at: now,
    }
}

/// What a finalize varies between these tests. Everything else it takes — the
/// guard over a stored candidate and opaque home storage — is the same in all
/// of them.
#[derive(Default)]
struct Commit<'a> {
    album: Option<crate::tables::NewAlbum<'a>>,
    track_files: &'a [crate::TrackFile],
    rows: crate::tables::ImportRows<'a>,
    files: Vec<crate::service::PreparedImportFile>,
    cover: Option<&'a bae_records::NewCover>,
    previews: &'a [bae_records::NewReleasePreview],
    embedded_pictures: &'a [bae_records::NewEmbeddedPicture],
    fills: bae_records::PeopleFillsWrite,
}

/// The real guard over a scanned candidate the import has claimed: stored by
/// the scan, prepared (one edit, so it has a state row), and owned by
/// `import-1`, as the import queue leaves it when it commits.
async fn claimed_candidate_guard(db: &Store) -> crate::tables::ImportCommitGuard {
    use crate::tables::import_state::tests::{
        pane_candidate_key, pane_candidate_path, stored_pane_candidate, PaneControls,
    };
    let tables = crate::tables::ImportTables::new(db.clone());
    let (_, content_hash) = stored_pane_candidate(db).await;
    PaneControls::of_pane_candidate(db)
        .type_field(&content_hash, crate::CandidateEditField::PressingYear, "2026")
        .await
        .unwrap();
    let state = tables
        .load_import_candidate_state(&content_hash)
        .await
        .unwrap()
        .expect("the edit stored the candidate's state");
    let candidate_key = pane_candidate_key();
    assert_eq!(
        tables.claim_candidate_import(&candidate_key, "import-1", None).await.unwrap(),
        crate::tables::ImportClaim::Claimed { identification: None }
    );
    let reading = crate::tables::import_state::tests::stored_reading(db, &candidate_key).await;
    crate::tables::ImportCommitGuard::Candidate {
        candidate_key,
        source: crate::release_candidate::CandidateSource {
            path: pane_candidate_path(),
            scope: crate::folder_scanner::ReleaseFileScope::Direct,
            parts: Vec::new(),
        },
        expectation: crate::service::ImportExpectation {
            candidate: crate::CandidateAsRead {
                content_hash,
                file_edit_revision: state.file_edits.revision,
                metadata_revision: state.metadata_revision,
            },
            file_tag_snapshot: reading,
        },
        import_id: "import-1".to_string(),
    }
}

/// Finalize `release` through the real guard over a claimed candidate. Its
/// tracks sit on its one CD ([`test_track`]).
async fn commit_import(db: &Store, release: &DbRelease, commit: Commit<'_>) {
    let guard = claimed_candidate_guard(db).await;
    let mediums = [bae_records::DbReleaseMedium::new_test(&release.id)];
    ImportTables::new(db.clone())
        .finalize_import_atomic(
            &coven::UuidIds,
            guard,
            commit.album,
            release,
            commit.track_files,
            crate::tables::ImportRows { mediums: &mediums, ..commit.rows },
            commit.files,
            commit.cover,
            commit.previews,
            commit.embedded_pictures,
            commit.fills,
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn finalize_refuses_metadata_that_changed_after_queue_admission() {
    let (db, tmp) = temp_db(crate::TEST_SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    let tables = crate::tables::ImportTables::new(db.clone());
    let root = tmp.path().join("watch").to_path_buf();
    let candidate_path = std::path::PathBuf::from(&root).join("Album");
    let files = crate::folder_scanner::CategorizedFiles {
        files: vec![crate::folder_scanner::CandidateFile {
            file: crate::folder_scanner::ScannedFile::new(
                candidate_path.join("01.flac"),
                "01.flac".to_string(),
                123,
                1,
            )
            .with_test_flac_audio(),
            role: crate::folder_scanner::FileRole::Audio,
        }],
        parts: Vec::new(),
    };
    let candidate = crate::tables::tests::candidate_with(
        std::path::Path::new(&root),
        "Album",
        files,
        crate::folder_scanner::ReleaseFileScope::Direct,
    );
    let content_hash = candidate.files.content_hash();
    let pane = crate::tables::import_state::tests::PaneControls::of(&db, &candidate);
    tables.add_watched_import_folder(std::path::Path::new(&root)).await.unwrap();
    let generation = tables
        .begin_folder_scan(std::path::Path::new(&root), crate::VolumeKind::Local)
        .await
        .unwrap();
    tables
        .save_folder_scan_item(
            std::path::Path::new(&root),
            generation,
            &crate::folder_scanner::ScanItem::Valid(candidate),
        )
        .await
        .unwrap()
        .expect("the current scan accepts the candidate");

    pane.type_field(&content_hash, crate::CandidateEditField::PressingYear, "2026").await.unwrap();
    let release = DbRelease::new_test("album-never-written", "release-never-written");
    let error = tables
        .finalize_import_atomic(
            &coven::UuidIds,
            crate::tables::ImportCommitGuard::Candidate {
                candidate_key: crate::CandidateKey::folder(&candidate_path),
                source: crate::release_candidate::CandidateSource {
                    path: candidate_path,
                    scope: crate::folder_scanner::ReleaseFileScope::Direct,
                    parts: Vec::new(),
                },
                expectation: crate::service::ImportExpectation {
                    candidate: crate::CandidateAsRead {
                        content_hash,
                        file_edit_revision: 0,
                        metadata_revision: 0,
                    },
                    file_tag_snapshot: crate::file_tag_snapshot::FileTagSnapshot {
                        scan_generation: 0,
                        file_edit_revision: 0,
                        files: Vec::new(),
                        pictures: Vec::new(),
                    },
                },
                import_id: "import-1".to_string(),
            },
            None,
            &release,
            &[],
            crate::tables::ImportRows::default(),
            Vec::new(),
            None,
            &[],
            &[],
            bae_records::PeopleFillsWrite::default(),
        )
        .await
        .expect_err("the final transaction must re-check the queued metadata revision");

    assert!(
        matches!(
            error,
            bae_store::WriteError::Refused(crate::tables::ImportCommitRefusal::CandidateMoved(
                crate::service::CandidateMoved::MetadataChanged(_)
            ))
        ),
        "{error:?}"
    );
    assert!(records.find_release_by_id("release-never-written").await.unwrap().is_none());
}

/// An import prepared against an existing album that a later write emptied
/// and deleted fails plainly, as the album being gone, and writes nothing.
#[tokio::test]
async fn finalize_refuses_an_album_deleted_since_the_import_was_prepared() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    bae_records::test_fixtures::seed_person_album_release(&db).await;
    let guard = claimed_candidate_guard(&db).await;

    // The album's only release leaves, and the album with it.
    bae_records::test_fixtures::delete_release(&records, RELEASE_A).await;
    assert!(records.find_album_by_id(ALBUM_A).await.unwrap().is_none());

    let release = DbRelease::new_test(ALBUM_A, "release-never-written");
    let error = ImportTables::new(db.clone())
        .finalize_import_atomic(
            &coven::UuidIds,
            guard,
            None,
            &release,
            &[],
            crate::tables::ImportRows::default(),
            Vec::new(),
            None,
            &[],
            &[],
            bae_records::PeopleFillsWrite::default(),
        )
        .await
        .expect_err("the commit checks the album it files under inside its own write");

    assert!(
        matches!(
            &error,
            bae_store::WriteError::Refused(ImportCommitRefusal::AlbumGone { album_id })
                if album_id == ALBUM_A
        ),
        "{error:?}"
    );
    assert!(records.find_release_by_id("release-never-written").await.unwrap().is_none());
    assert!(matches!(
        crate::ImportError::from(error),
        crate::ImportError::AlbumGone { album_id } if album_id == ALBUM_A
    ));
}

#[tokio::test]
async fn finalize_import_persists_composer_work_and_role_rows() {
    let (db, tmp) = temp_db(crate::TEST_SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    let now = bae_util::timestamp::parse_rfc3339("2026-01-01T00:00:00Z").unwrap();

    let album_person = test_person(PERSON_ALBUM, "Album Artist A", now);
    let composer = DbPerson {
        sort_name: Some("Composer Artist A".to_string()),
        musicbrainz_artist_id: Some("mb-artist-composer-a".to_string()),
        ..test_person(PERSON_COMPOSER, "Composer Artist A", now)
    };
    records.insert_person(&album_person).await.unwrap();
    records.insert_person(&composer).await.unwrap();

    let album = test_album(ALBUM_A, "Album Title A", now);
    let album_people =
        [bae_records::DbAlbumPerson::new(&coven::UuidIds, &album.id, &album_person.id, 0, now)];
    let release = DbRelease { ..test_release(RELEASE_A, &album.id, now) };
    let track_files = vec![crate::TrackFile {
        db_track: test_track(TRACK_A, &release.id, "Track Title A", now),
        audio: crate::TrackAudio::Standalone {
            file_path: tmp.path().join("Track.flac"),
            source_audio: scanned_flac(),
        },
    }];
    let works = vec![DbWork {
        id: WORK_A.to_string(),
        title: "Work Title A".to_string(),
        disambiguation: None,
        work_type: Some("work".to_string()),
        musicbrainz_work_id: "mb-work-a".to_string(),
        created_at: now,
    }];
    let work_people = vec![DbWorkPerson::new(
        WORK_A,
        &composer.id,
        0,
        bae_catalogs::catalog::Catalog::MusicBrainz,
        bae_types::credit_role::CreditedAs::of(bae_types::credit_role::CreditRoleKind::Composer),
        None,
        now,
    )];
    let track_works = vec![DbTrackWork::new(
        TRACK_A,
        WORK_A,
        0,
        bae_catalogs::catalog::Catalog::MusicBrainz,
        TRACK_WORK_A.to_string(),
        now,
    )];
    let release_roles = vec![DbReleasePersonRole::new(
        &release.id,
        &composer.id,
        0,
        bae_catalogs::catalog::Catalog::Discogs,
        CreditedAs {
            role: CreditRole::Stated("conductor".to_string()),
            qualifiers: vec![RoleQualifier::Kind(QualifierKind::Assistant)],
        },
        None,
        RELEASE_ROLE_A.to_string(),
        now,
    )];
    let track_roles = vec![DbTrackPersonRole::new(
        TRACK_A,
        &composer.id,
        0,
        bae_catalogs::catalog::Catalog::MusicBrainz,
        CreditedAs::of(CreditRoleKind::Arranger),
        None,
        TRACK_ROLE_A.to_string(),
        now,
    )];

    let credits = [album_person.clone(), composer.clone()];
    let picked = [album_person.id.clone(), composer.id.clone()];
    commit_import(
        &db,
        &release,
        Commit {
            album: Some(crate::tables::NewAlbum { row: &album, picked_new: false }),
            track_files: &track_files,
            rows: crate::tables::ImportRows {
                artists: bae_records::PersonCredits { credits: &credits, picked: &picked },
                works: &works,
                work_people: &work_people,
                track_works: &track_works,
                release_person_roles: &release_roles,
                track_person_roles: &track_roles,
                album_people: &album_people,
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .await;

    use crate::test_fixtures::library_rows::{
        ReleaseRoleCountParams, TrackRoleCountParams, TracksPerformingParams, WorkComposersParams,
    };
    let composer_name = composer.name.clone();
    let (composers, release_roles, performing, track_roles) = db
        .read(|sql| {
            let composers =
                bae_store::statement_row(&sql, &WorkComposersParams { work: WORK_A.to_string() })?
                    .composers;
            let release_roles = bae_store::statement_row(
                &sql,
                &ReleaseRoleCountParams {
                    role: "9b72bbbf-621e-41ca-8930-1623b643a20d".to_string(),
                },
            )?
            .held;
            let performing: Vec<String> = bae_store::statement_rows(
                &sql,
                &TracksPerformingParams { work: WORK_A.to_string() },
            )?
            .into_iter()
            .map(|row| row.track_id)
            .collect();
            let track_roles = bae_store::statement_row(
                &sql,
                &TrackRoleCountParams { role: "fa0c8483-f09a-4b69-8903-b1ebcdc31322".to_string() },
            )?
            .held;
            Ok((composers, release_roles, performing, track_roles))
        })
        .await
        .unwrap();
    assert_eq!(composers, Some(composer_name), "the work is the composer's");
    assert_eq!(release_roles, 1);
    assert_eq!(performing, [TRACK_A], "the track performs the work");
    assert_eq!(track_roles, 1);
}

/// An import reads as importing from its start until the write of its
/// release, which takes the row to Done: the import is held with every step
/// but that write done, and the list reads it as importing from the start to
/// the hold. No delivery after shows the row on Found with its import ended,
/// gone from Found with no release, or on Done still importing.
#[tokio::test(flavor = "multi_thread")]
async fn an_import_reads_as_importing_until_its_release_is_written() {
    let fixture = Fixture::importing("standing-import-to-done").await;
    let dir = fixture.disc_id_candidate("Album");
    let key = crate::CandidateKey::folder(&dir);
    fixture.identify_ready(&dir, "mb-standing-import", "rg-standing-import").await;

    let list = list_subscription(&fixture, page_window(50)).await;
    let initial = next_page(&fixture, &list).await;
    assert!(page_rows(&initial)[&key].1.import_step().is_none());
    let tables = crate::tables::ImportTables::new(fixture.db.clone());
    assert_eq!(tables.load_tab_counts().await.unwrap().done, 0);
    // The pane reads where the candidate stands and whether this device
    // imported it in one read; it is followed beside the list so no read of
    // it is passed over.
    let mut pane = fixture.import.follow_candidate_head_for_test(Some(key.clone()));
    pane.next_inline().await.expect("the query stays open").result.unwrap();
    let pane_saw_both = bae_util::test_spawn::task(async move {
        loop {
            let detail = pane
                .next_inline()
                .await
                .expect("the query stays open")
                .result
                .unwrap()
                .expect("the candidate stays stored");
            if matches!(detail.stage, crate::CandidateStage::Imported { .. }) {
                return detail.live.facts.importing();
            }
        }
    });

    let writes = fixture.import.hold_imports(crate::import_cancel::HoldPoint::Write);
    fixture.import.start_import(&key).await.unwrap();
    let started =
        fixture.import.read_list_for_test(list.request().clone(), Vec::new()).await.unwrap();
    assert!(
        page_rows(&started)[&key].1.import_step().is_some(),
        "the row reads as importing once the import starts"
    );
    tokio::time::timeout(HANG_GUARD, writes.reached())
        .await
        .expect("the import reaches the write of its release");
    let held = next_page(&fixture, &list).await;
    assert!(
        page_rows(&held)[&key].1.import_step().is_some(),
        "the list reads the row as importing while its release is not written"
    );
    assert_eq!(tables.load_tab_counts().await.unwrap().done, 0);

    writes.release();
    loop {
        let snapshot = next_page(&fixture, &list).await;
        match page_rows(&snapshot).remove(&key) {
            Some((_, live)) => assert!(
                live.import_step().is_some(),
                "a delivery shows the row on Found with its import ended: {live:?}"
            ),
            None => {
                assert_eq!(
                    tables.load_tab_counts().await.unwrap().done,
                    1,
                    "the row left Found without its release"
                );
                break;
            }
        }
    }
    assert!(
        !tokio::time::timeout(HANG_GUARD, pane_saw_both)
            .await
            .expect("the pane reads the release")
            .expect("the pane is followed to the end"),
        "a read shows the release beside the import still going"
    );
}

/// An import whose credit's MusicBrainz and Discogs ids name two library
/// artists, and whose label's two ids name two library labels, imports: the
/// MusicBrainz id decides each, and the Discogs ids that disagree are dropped,
/// so every library artist and label stays as it was.
#[tokio::test]
async fn an_import_whose_ids_name_two_library_entries_goes_by_musicbrainz() {
    let (db, tmp) = temp_db(crate::TEST_SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    let now = bae_util::timestamp::parse_rfc3339("2026-01-01T00:00:00Z").unwrap();
    let by_discogs = DbPerson {
        discogs_artist_id: Some("discogs-1".to_string()),
        ..test_person("artist-by-discogs", "Artist Name", now)
    };
    let by_musicbrainz = DbPerson {
        musicbrainz_artist_id: Some("mb-1".to_string()),
        ..test_person("artist-by-musicbrainz", "Artist Name", now)
    };
    for artist in [&by_discogs, &by_musicbrainz] {
        records.insert_person(artist).await.unwrap();
    }
    use bae_records::test_fixtures::labels::{add_label, label, with_ids};
    add_label(&db, "Label Name", None, Some("7190")).await;
    let label_by_musicbrainz = add_label(&db, "Other Label Name", Some("mb-label"), None).await;

    let incoming = DbPerson {
        discogs_artist_id: Some("discogs-1".to_string()),
        musicbrainz_artist_id: Some("mb-1".to_string()),
        ..test_person("artist-incoming", "Artist Name", now)
    };
    let album = test_album(ALBUM_A, "Album Title A", now);
    let mut release = test_release(RELEASE_A, &album.id, now);
    release.pressing.typed.labels =
        vec![with_ids(label(Some("Label Name"), Some("LN 1")), Some("mb-label"), Some("7190"))];
    let track = test_track(TRACK_A, &release.id, "Track Title A", now);
    let track_files = vec![crate::TrackFile {
        db_track: track.clone(),
        audio: crate::TrackAudio::Standalone {
            file_path: tmp.path().join("Track.flac"),
            source_audio: scanned_flac(),
        },
    }];
    let credits = [incoming.clone()];
    let album_people =
        [bae_records::DbAlbumPerson::new(&coven::UuidIds, &album.id, &incoming.id, 0, now)];
    let track_people =
        [bae_records::DbTrackPerson::new(&coven::UuidIds, &track.id, &incoming.id, 0, now)];

    commit_import(
        &db,
        &release,
        Commit {
            album: Some(crate::tables::NewAlbum { row: &album, picked_new: false }),
            track_files: &track_files,
            rows: crate::tables::ImportRows {
                artists: bae_records::PersonCredits { credits: &credits, picked: &[] },
                album_people: &album_people,
                track_people: &track_people,
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .await;

    let credited: Vec<String> = records
        .get_people_for_album(&album.id)
        .await
        .unwrap()
        .into_iter()
        .map(|artist| artist.artist.id)
        .collect();
    assert_eq!(credited, std::slice::from_ref(&by_musicbrainz.id));
    for artist in [&by_discogs, &by_musicbrainz] {
        let stored = records.find_person_by_id(&artist.id).await.unwrap().unwrap();
        assert_eq!(
            (stored.discogs_artist_id, stored.musicbrainz_artist_id),
            (artist.discogs_artist_id.clone(), artist.musicbrainz_artist_id.clone())
        );
    }
    let placed: Vec<Option<String>> = records
        .get_releases_for_album(&album.id)
        .await
        .unwrap()
        .into_iter()
        .flat_map(|release| release.pressing.typed.labels)
        .map(|label| label.name().map(str::to_string))
        .collect();
    assert_eq!(
        placed,
        [Some("Other Label Name".to_string())],
        "the label is the one by MusicBrainz"
    );
    let stored = bae_records::test_fixtures::labels::stored_label(&db, &label_by_musicbrainz).await;
    assert_eq!(stored.discogs_label_id, None);
}

/// Put an album titled `title` of one release and one track in the library
/// under `album_id`.
async fn seed_album_with_id(db: &Store, album_id: &str, title: &str) {
    let records = bae_records::test_fixtures::test_records(db);
    let artist = test_person(
        &coven::IdSource::new_id(&coven::UuidIds).to_string(),
        "Seeded Artist",
        time::UtcDateTime::UNIX_EPOCH,
    );
    records.insert_person(&artist).await.unwrap();
    let mut album = DbAlbum::new_test(title, &coven::UuidIds);
    album.id = album_id.to_string();
    let release =
        DbRelease::new_test(&album.id, &coven::IdSource::new_id(&coven::UuidIds).to_string());
    records
        .insert_album_with_release_and_tracks(
            &album,
            &[bae_records::DbAlbumPerson::new_test(&album.id, &artist.id)],
            &release,
            &[bae_records::DbReleaseMedium::new_test(&release.id)],
            &[DbTrack::new_test(
                &release.id,
                &coven::IdSource::new_id(&coven::UuidIds).to_string(),
                "Track 1",
                1,
            )],
            &[],
        )
        .await
        .unwrap();
}

/// The record of one MusicBrainz pressing of the release group `mb-group`.
fn record_of_group() -> Vec<bae_catalogs::records::ReleaseRecord> {
    use bae_catalogs::catalog::Catalog;
    use bae_catalogs::records::{MetadataRef, ReleaseRecord};
    vec![ReleaseRecord::stored(
        &MetadataRef::new(Catalog::MusicBrainz, "mb-release".to_string()).unwrap(),
        Some("mb-group".to_string()),
    )]
}

/// Commit a New album pick for a release of the group `records` names, and
/// return the album the release files under.
async fn commit_new_album_pick(
    db: &Store,
    records: &[bae_catalogs::records::ReleaseRecord],
) -> String {
    let now = time::UtcDateTime::UNIX_EPOCH;
    let album = test_album(ALBUM_A, "Album Title", now);
    let release = test_release(RELEASE_A, &album.id, now);
    commit_import(
        db,
        &release,
        Commit {
            album: Some(crate::tables::NewAlbum { row: &album, picked_new: true }),
            rows: crate::tables::ImportRows { records, ..Default::default() },
            ..Default::default()
        },
    )
    .await;
    bae_records::test_fixtures::test_records(db)
        .find_release_by_id(RELEASE_A)
        .await
        .unwrap()
        .expect("the commit wrote the release")
        .album_id
}

/// A New album pick whose group's album an import of the group committed
/// after this import was prepared keeps its own id, and leaves the group's
/// album as it was.
#[tokio::test]
async fn a_new_album_pick_beside_a_group_album_committed_since_keeps_its_own_id() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let records = record_of_group();
    let group_id = bae_records::identity::album_id_for_records(&records).expect("a named group");
    seed_album_with_id(&db, &group_id, "Group Album Title").await;

    assert_eq!(commit_new_album_pick(&db, &records).await, ALBUM_A);
    let library = bae_records::test_fixtures::test_records(&db);
    let group_album = library.find_album_by_id(&group_id).await.unwrap().unwrap();
    assert_eq!(group_album.title, "Group Album Title");
    let own_album = library.find_album_by_id(ALBUM_A).await.unwrap().unwrap();
    assert_eq!(own_album.title, "Album Title");
}

/// A New album pick whose group has no album in the library takes the
/// group's id.
#[tokio::test]
async fn a_new_album_pick_with_no_group_album_takes_the_groups_id() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let records = record_of_group();
    let group_id = bae_records::identity::album_id_for_records(&records).expect("a named group");

    assert_eq!(commit_new_album_pick(&db, &records).await, group_id);
    let library = bae_records::test_fixtures::test_records(&db);
    assert_eq!(library.find_album_by_id(&group_id).await.unwrap().unwrap().title, "Album Title");
    assert!(library.find_album_by_id(ALBUM_A).await.unwrap().is_none());
}
