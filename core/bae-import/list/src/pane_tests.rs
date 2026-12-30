//! One candidate as the pane reads it: its verdict resumed, its records as
//! the row names them, where the list places it, what is running for it, and
//! a folder that failed validation read whole.

use super::*;
use crate::list::ImportListItem;
use crate::tests::*;
use bae_catalogs::catalog::{Catalog, LookupCatalog};
use bae_catalogs::records::PayloadSource;
use bae_identify::TerminalVerdict;
use bae_import_base::folder_scanner::{FileVersion, ScanItem};
use bae_import_base::ImportFailure;
use bae_import_base::MetadataProvenance;
use bae_import_base::TriageTab;
use bae_import_tables::import_state::tests::*;
use bae_import_tables::tests::folder_below;
use bae_import_tables::tests::*;
use bae_import_tables::{AnswerPictures, NewImportCandidateVerdict};
use bae_store::test_fixtures::empty_db;
use bae_store::test_fixtures::fixed_now;
use std::path::PathBuf;

#[path = "pane_tests/discogs_notice.rs"]
pub mod discogs_notice;
#[path = "pane_tests/growth.rs"]
pub mod growth;
#[path = "pane_tests/parts.rs"]
pub mod parts;
#[path = "pane_tests/reruns.rs"]
pub mod reruns;
#[path = "pane_tests/stage.rs"]
pub mod stage;

/// A MusicBrainz release linking a Discogs release, in a group linking
/// AllMusic and Wikidata.
fn musicbrainz_release_linked_out(release_id: &str, group_id: &str) -> serde_json::Value {
    let mut release = musicbrainz_release(release_id, "Linked Album");
    release["release-group"] = serde_json::json!({ "id": group_id });
    release["relations"] = serde_json::json!([{
        "target-type": "url",
        "type": "discogs",
        "url": { "resource": "https://www.discogs.com/release/4242" }
    }]);
    release
}

fn release_group_linked_out() -> serde_json::Value {
    serde_json::json!({
        "id": "mb-group",
        "relations": [
            { "url": { "resource": "https://www.allmusic.com/album/mw0000424242" } },
            { "url": { "resource": "https://www.wikidata.org/wiki/Q424242" } }
        ]
    })
}

/// Which catalogs describe a pick is read off its stored release once:
/// the queue's row and the pane's detail name the same records, in the order
/// surfaces list catalogs — the pick's own, the release its document links,
/// and the two its release group links.
#[tokio::test]
async fn the_row_and_the_pane_name_the_same_records() {
    let (db, _tmp, root) = watched_root_over(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    let tables = bae_import_tables::ImportTables::new(db.clone());
    let candidate = scanned(&db, &root, "Album").await;
    save_verdict(&db, &candidate, "mb-verdict").await;
    tables
        .save_source_release(
            &bae_catalogs::payloads::ReleasePayloads::for_test(
                bae_catalogs::records::LookupRef::new(LookupCatalog::MusicBrainz, "mb-linked"),
                musicbrainz_release_linked_out("mb-linked", "mb-group").to_string(),
                vec![bae_catalogs::records::SourcePayload::new(
                    PayloadSource::MusicBrainzReleaseGroup,
                    "mb-group",
                    release_group_linked_out().to_string(),
                )],
            )
            .extract()
            .unwrap(),
        )
        .await
        .unwrap();
    let draft = tables
        .load_import_candidate_pane_rows(&candidate.files.content_hash())
        .await
        .unwrap()
        .draft
        .release_edit();
    bae_import_tables::ImportTables::new(db.clone())
        .replace_metadata(
            &candidate.files.content_hash(),
            &bae_import_base::CandidateKey::folder(&candidate.path),
            &draft,
            Some(&MetadataProvenance::ExternalRelease {
                record: bae_catalogs::records::LookupRef::new(
                    LookupCatalog::MusicBrainz,
                    "mb-linked".to_string(),
                ),
            }),
            &[],
        )
        .await
        .unwrap();
    bae_import_tables::ImportTables::new(db.clone())
        .replace_link(
            &candidate.files.content_hash(),
            Some(&bae_import_base::ReleaseLink::Pressing(bae_identify::PressingLink {
                record: bae_catalogs::records::LookupRef::new(
                    LookupCatalog::MusicBrainz,
                    "mb-linked",
                ),
                partners: vec![],
            })),
            &[],
        )
        .await
        .unwrap();

    let projection =
        import_list.load_import_list_read(request(TriageTab::Pending).await).await.unwrap();
    let row = rows(&projection).remove(0);
    let bae_import_base::triage::TriageReading::Identified { records, .. } = &row.reading else {
        panic!("a picked row reads as identified, got {:?}", row.reading);
    };
    assert_eq!(
        records.iter().map(|record| (record.catalog(), record.key())).collect::<Vec<_>>(),
        vec![
            (Catalog::MusicBrainz, "mb-linked"),
            (Catalog::Discogs, "4242"),
            (Catalog::AllMusic, "mw0000424242"),
            (Catalog::Wikidata, "Q424242"),
        ]
    );

    let detail = import_list
        .load_import_candidate(&bae_import_base::CandidateKey::folder(&candidate.path))
        .await
        .unwrap()
        .expect("the scanned candidate has a pane");
    assert!(
        matches!(detail.placement, crate::CandidatePanePlacement::Pending { .. }),
        "a picked candidate is pending, got {:?}",
        detail.placement
    );
    assert_eq!(
        detail.draft().expect("a picked candidate holds a draft").records.as_ref(),
        Some(records),
        "the pane names the records the queue's row does"
    );
}

/// A scanned hi-res folder with a stored verdict whose pick the folder rules
/// out: the verdict as stored, and the candidate.
async fn scanned_with_a_ruled_out_verdict(
    db: &bae_store::Store,
    root: &std::path::Path,
) -> (bae_import_base::folder_scanner::FolderCandidate, TerminalVerdict) {
    let tables = bae_import_tables::ImportTables::new(db.clone());
    let mut candidate = candidate(root, "Album");
    for file in &mut candidate.files.files {
        if let Some(audio) = &mut file.file.source_audio {
            audio.format.sample_rate_hz = 96_000;
            audio.format.bits_per_sample = Some(24);
        }
    }
    tables.add_watched_import_folder(root).await.unwrap();
    let generation =
        tables.begin_folder_scan(root, bae_import_base::VolumeKind::Local).await.unwrap();
    tables
        .save_folder_scan_item(root, generation, &ScanItem::Valid(candidate.clone()))
        .await
        .unwrap();
    tables.finish_folder_scan(root, generation, None).await.unwrap();
    let conflict = bae_identify::MediumConflict::NotCdAudio;
    let TerminalVerdict::Found { mut findings, track_count, ledger } = verdict("mb-verdict", None)
    else {
        unreachable!("verdict builds a found verdict");
    };
    findings.medium_conflict = Some(conflict);
    let stored = TerminalVerdict::Found { findings, track_count, ledger };
    assert!(tables
        .store_verdict(
            &NewImportCandidateVerdict {
                content_hash: candidate.files.content_hash(),
                file_edit_revision: 0,
                candidate_key: candidate.key(),
                verdict: stored.clone(),
                signals: bae_identify::signals::SettledSignals::of(
                    bae_identify::signals::Signals {
                        pane: bae_identify::signals::PaneSignals {
                            origin: bae_catalogs::AudioOrigin {
                                source: None,
                                not_cd_rate: Some(96_000)
                            },
                            disc_id: bae_identify::signals::DiscIdSignal::Absent,
                            barcode: bae_identify::signals::BarcodeSignal::Absent,
                            text: bae_identify::signals::TextSignal::Settled {
                                catalogs: Vec::new(),
                                free_text: Vec::new(),
                            },
                            isrcs: Vec::new(),
                            track_titles: Vec::new()
                        },
                        text_pool: Vec::new()
                    }
                )
                .expect("no signal is still scanning"),
                pick: None,
                releases: Vec::new(),
                pictures: AnswerPictures::Read,
            },
            &coven::UuidIds
        )
        .await
        .unwrap());
    (candidate, stored)
}

/// A verdict whose releases the folder's files rule out reads back as the
/// check the pane states beside Import, and the resumed state reads where
/// the audio came from, and the rate that rules a CD out, off the stored
/// signals.
#[tokio::test]
async fn a_verdict_the_folder_rules_out_reads_back_as_its_failed_check() {
    let (db, _tmp, root) = watched_root_over(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    let tables = bae_import_tables::ImportTables::new(db.clone());
    let (candidate, stored) = scanned_with_a_ruled_out_verdict(&db, &root).await;
    let conflict = bae_identify::MediumConflict::NotCdAudio;

    let state = tables
        .load_import_candidate_state(&candidate.files.content_hash())
        .await
        .unwrap()
        .expect("the candidate has a state row");
    assert_eq!(state.identify.expect("the verdict reads back").verdict, stored);
    let pane = import_list
        .load_import_candidate(&bae_import_base::CandidateKey::folder(&candidate.path))
        .await
        .unwrap()
        .expect("the scanned candidate reads back");
    assert_eq!(
        pane.placement,
        crate::CandidatePanePlacement::Pending {
            folder_check: Some(bae_identify::FolderCheck::MediumDisagrees { folder: conflict }),
        }
    );
    let detail = import_list
        .load_import_candidate(&bae_import_base::CandidateKey::folder(&candidate.path))
        .await
        .unwrap()
        .expect("the candidate reads back");
    assert!(
        matches!(detail.resumed_identify_state, bae_identify::IdentifyStateView::Found { .. }),
        "a found verdict resumes as Found, got {:?}",
        detail.resumed_identify_state
    );
    assert_eq!(
        detail.not_cd_rate,
        Some(96_000),
        "the pane's head carries the rate the origin rules out a CD at"
    );
}

/// The pane reads only the Disc IDs and barcodes that name a file of the
/// candidate, the Disc IDs first, each list in reading order.
#[tokio::test]
async fn the_detail_reads_only_the_evidence_that_names_a_file() {
    use bae_identify::signals::{BarcodeSignal, ComputedDiscId, DiscIdSignal, SourcedValue};
    let (db, _tmp, root) = watched_root_over(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    let tables = bae_import_tables::ImportTables::new(db.clone());
    let candidate = scanned(&db, &root, "Album").await;
    assert!(tables
        .store_verdict(
            &NewImportCandidateVerdict {
                content_hash: candidate.files.content_hash(),
                file_edit_revision: 0,
                candidate_key: candidate.key(),
                verdict: verdict("mb-verdict", None),
                signals: bae_identify::signals::SettledSignals::of(
                    bae_identify::signals::Signals {
                        pane: bae_identify::signals::PaneSignals {
                            origin: bae_catalogs::AudioOrigin::default(),
                            disc_id: DiscIdSignal::Computed {
                                discs: vec![
                                    ComputedDiscId {
                                        disc_id: "no-file".to_string(),
                                        source_file: None
                                    },
                                    ComputedDiscId {
                                        disc_id: "from-log".to_string(),
                                        source_file: Some("Disc 1/Album.log".to_string()),
                                    },
                                ],
                            },
                            barcode: BarcodeSignal::Settled {
                                codes: vec![
                                    SourcedValue::in_file(
                                        "5099969394522".to_string(),
                                        "Back.jpg".to_string()
                                    ),
                                    SourcedValue::new("0602527336459".to_string()),
                                    SourcedValue::in_file(
                                        "5099969394539".to_string(),
                                        "Inlay.jpg".to_string()
                                    ),
                                ],
                            },
                            text: bae_identify::signals::TextSignal::Settled {
                                catalogs: Vec::new(),
                                free_text: Vec::new(),
                            },
                            isrcs: Vec::new(),
                            track_titles: Vec::new()
                        },
                        text_pool: Vec::new()
                    }
                )
                .expect("no signal is still scanning"),
                pick: None,
                releases: Vec::new(),
                pictures: AnswerPictures::Read,
            },
            &coven::UuidIds
        )
        .await
        .unwrap());

    let detail = import_list
        .load_import_candidate(&bae_import_base::CandidateKey::folder(&candidate.path))
        .await
        .unwrap()
        .expect("the candidate reads back");

    let evidence = |signal, value: &str, file_id: &str| bae_import_base::FileEvidence {
        signal,
        value: value.to_string(),
        file_id: file_id.to_string(),
    };
    assert_eq!(
        detail.file_evidence,
        vec![
            evidence(bae_import_base::EvidenceSignal::DiscId, "from-log", "Disc 1/Album.log"),
            evidence(bae_import_base::EvidenceSignal::Barcode, "5099969394522", "Back.jpg"),
            evidence(bae_import_base::EvidenceSignal::Barcode, "5099969394539", "Inlay.jpg"),
        ]
    );
}

/// The detail resumes the stored verdict's matches.
#[tokio::test]
async fn the_detail_resumes_the_stored_verdict() {
    let (db, _tmp, root) = watched_root_over(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    let candidate = scanned(&db, &root, "Album").await;
    save_verdict(&db, &candidate, "mb-verdict").await;

    let detail = import_list
        .load_import_candidate(&bae_import_base::CandidateKey::folder(&candidate.path))
        .await
        .unwrap()
        .expect("the scanned candidate reads back");

    let bae_identify::IdentifyStateView::Found { cards, .. } = &detail.resumed_identify_state
    else {
        panic!("expected the stored Found, got {:?}", detail.resumed_identify_state);
    };
    assert_eq!(
        cards
            .groups
            .iter()
            .flat_map(|group| group.pressings())
            .flat_map(|row| &row.releases)
            .map(|result| result.release_id.as_str())
            .collect::<Vec<_>>(),
        vec!["mb-verdict"]
    );
}

/// The detail resumes the ledger stored with the verdict.
#[tokio::test]
async fn the_detail_resumes_the_ledger_the_run_recorded() {
    let (db, _tmp, root) = watched_root_over(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    let candidate = scanned(&db, &root, "Album").await;
    // The disc ID's lookup found the verdict's release, as the run last read
    // it.
    let found = verdict("mb-verdict", None)
        .findings()
        .expect("a found verdict holds findings")
        .matches
        .clone();
    let ledger = bae_identify::IdentifyRunView {
        providers: vec![LookupCatalog::MusicBrainz],
        disc_id: bae_identify::DiscIdStepView::Read {
            discs: vec![bae_identify::DiscIdRow {
                disc_id: "disc-1".to_string(),
                lookup: bae_identify::LookupView::answered(&found),
            }],
        },
        barcode: bae_identify::BarcodeStepView::Absent,
        catalog: bae_identify::CatalogStepView::NoneFound,
        isrc: bae_identify::IsrcStepView::Absent,
        search: bae_identify::SearchStepView::NotNeeded,
        artwork_image: None,
    };
    save_verdict_with_ledger(&db, &candidate, "mb-verdict", Some(ledger.clone())).await;

    let detail = import_list
        .load_import_candidate(&bae_import_base::CandidateKey::folder(&candidate.path))
        .await
        .unwrap()
        .expect("the scanned candidate reads back");

    let bae_identify::IdentifyStateView::Found { run: Some(run), .. } =
        detail.resumed_identify_state
    else {
        panic!("a stored Found resumes with the ledger its run recorded");
    };
    assert_eq!(run, ledger);
    assert_eq!(run.providers, vec![LookupCatalog::MusicBrainz]);
    let bae_identify::DiscIdStepView::Read { discs } = run.disc_id else {
        panic!("the disc ID the run read");
    };
    assert!(matches!(discs.as_slice(), [bae_identify::DiscIdRow {
        disc_id,
        lookup: bae_identify::LookupView::Found { count: 1, .. },
    }] if disc_id == "disc-1"));
}

/// A verdict stored for another file-edit revision does not resume: one
/// stored over the folder's file decisions while a pass that read the folder
/// before they landed lists it.
#[tokio::test]
async fn a_verdict_from_another_revision_does_not_resume() {
    let lib = Library::over(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(lib.db.clone());
    lib.run(
        lib.scan("Album")
            + lib.file_decision("Album")
            + lib.scan_revised("Album", 0)
            + lib.concluded_at("Album", verdict("mb-verdict", None), 1),
    )
    .await;
    let key = lib.key("Album");

    let detail = import_list
        .load_import_candidate(&key)
        .await
        .unwrap()
        .expect("the scanned candidate still reads back");

    assert_eq!(detail.resumed_identify_state, bae_identify::IdentifyStateView::Idle);
}

/// One read of the pane runs its eight statements: the head, and one for each
/// part of the draft.
#[tokio::test]
async fn a_read_of_the_pane_runs_eight_statements() {
    let lib = Library::over(crate::TEST_SCHEMA).await;
    lib.run(lib.scan("release")).await;
    let import_list = crate::ImportList::new(lib.db.clone());
    let counter = lib.db.track_work_for_test().await.unwrap();
    import_list.load_pane_reads(&lib.key("release")).await.unwrap();
    assert_eq!(counter.take().app_read_statements, 8);
}

/// The pane of a candidate its import put in the library is placed Done, which
/// carries nothing of the candidate's draft: its folder check and its draft's
/// catalogs belong to a candidate still in the queue. Its import status names
/// the release imported from it, and it draws the folder's files from its
/// scan, holding no draft.
#[tokio::test]
async fn the_pane_of_an_imported_candidate_is_placed_done() {
    let lib = Library::over(crate::TEST_SCHEMA).await;
    let db = lib.db.clone();
    lib.run(lib.scan("release")).await;
    let candidate = lib.candidate("release");
    let key = candidate.key();
    let detail = |db: Store, key: bae_import_base::CandidateKey| async move {
        let import_list = crate::ImportList::new(db);
        import_list
            .load_import_candidate(&key)
            .await
            .unwrap()
            .expect("the scanned candidate has a pane")
    };

    assert!(matches!(
        detail(db.clone(), key.clone()).await.placement,
        crate::CandidatePanePlacement::Pending { .. }
    ));

    lib.run(lib.imported("release", "2026-01-01T00:00:00Z")).await;
    let (release_id, album_id) = (lib.release_id("release"), lib.album_id("release"));
    let done = detail(db.clone(), key.clone()).await;
    assert_eq!(done.placement, crate::CandidatePanePlacement::Done);
    let (_, draft) = crate::ImportList::new(db.clone()).load_pane_reads(&key).await.unwrap();
    assert!(draft.is_none(), "an imported candidate's draft reads return no draft");
    assert_eq!(
        done.import_status,
        Some(crate::CandidateImportStatus::Complete {
            release: bae_import_base::ImportedRelease {
                release_id: release_id.clone(),
                album_id: album_id.clone(),
            },
        })
    );
    assert!(!done.live.row.actions.contains(&bae_import_base::CandidateAction::Import));
    assert_eq!(
        done.stage,
        crate::CandidateStage::Imported {
            release: bae_import_base::ImportedRelease {
                release_id: release_id.clone(),
                album_id: album_id.clone(),
            },
        },
        "an imported candidate's pane reads no draft, whatever rows it holds"
    );
}

#[tokio::test]
async fn an_active_import_omits_its_previous_persisted_failure_from_the_detail() {
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    let tables = bae_import_tables::ImportTables::new(db.clone());
    let (_, hash) = stored_pane_candidate(&db).await;
    tables
        .save_import_candidate_failure(
            &hash,
            0,
            &ImportFailure::error_only("the prior attempt failed", fixed_now()),
        )
        .await
        .unwrap();

    let key = pane_candidate_key();
    tables.claim_candidate_import(&key, "import-1", None).await.unwrap();
    tables
        .move_candidate_import(
            &key,
            "import-1",
            Some(bae_import_base::ImportStep::Running(bae_import_base::ImportPhase::ReadingFiles)),
        )
        .await
        .unwrap();
    let detail = import_list
        .load_import_candidate(&key)
        .await
        .unwrap()
        .expect("the stored candidate has a detail");

    assert!(detail.live.facts.importing());
    assert_eq!(
        detail.live.row.actions,
        vec![
            bae_import_base::CandidateAction::CancelImport,
            bae_import_base::CandidateAction::RevealFolder
        ]
    );
    assert!(detail.failure().is_none());
}

/// The pane draws a queued import differently from a running one, and names
/// a running one's step, so its import status says the step the import is at.
#[tokio::test]
async fn the_pane_s_import_status_says_the_step_the_import_is_at() {
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    let tables = bae_import_tables::ImportTables::new(db.clone());
    stored_pane_candidate(&db).await;
    let key = pane_candidate_key();

    tables.claim_candidate_import(&key, "import-1", None).await.unwrap();
    for step in [
        bae_import_base::ImportStep::Preparing(bae_import_base::PrepareStep::Queued),
        bae_import_base::ImportStep::Preparing(bae_import_base::PrepareStep::ValidatingSourceFiles),
        bae_import_base::ImportStep::Running(bae_import_base::ImportPhase::MeasuringLoudness),
        bae_import_base::ImportStep::Running(bae_import_base::ImportPhase::Finalizing),
    ] {
        tables.move_candidate_import(&key, "import-1", Some(step)).await.unwrap();
        let detail = import_list
            .load_import_candidate(&key)
            .await
            .unwrap()
            .expect("the stored candidate has a detail");
        assert_eq!(detail.import_status, Some(crate::CandidateImportStatus::Importing { step }));
    }
}

/// The import list shows a folder that failed validation under Skipped, with
/// what its scan stored of it: the reason it failed, its tagged title and
/// artist, and its cover image. The list selects it like any row, and the head
/// of the pane that shows its details reads the same row. A scan that finds the
/// folder again finds it unchanged.
#[tokio::test]
async fn a_skipped_folder_is_listed_and_read_as_what_its_scan_read() {
    use bae_import_base::folder_scanner::{
        AudioDamage, InvalidCandidate, ProposedRole, SkippedFile, SkippedTags,
    };

    let (db, _tmp, root) = watched_root_over(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    let tables = bae_import_tables::ImportTables::new(db.clone());
    tables.add_watched_import_folder(&root).await.unwrap();
    let folder = PathBuf::from(&root).join("Half Copied");
    let version =
        |name: &str, size| FileVersion { path: folder.join(name), size, modified_at_ns: 1 };
    let invalid = InvalidCandidate {
        path: folder.clone(),
        name: "Half Copied".to_string(),
        watched_folder_path: root.clone(),
        relative_folder: bae_import_base::RelativeFolder::test("Half Copied"),
        grouping: None,
        files: vec![
            SkippedFile {
                relative_path: "01.flac".to_string(),
                file: version("01.flac", 1_000),
                role: ProposedRole::Audio,
            },
            SkippedFile {
                relative_path: "02.flac".to_string(),
                file: version("02.flac", 4_096),
                role: ProposedRole::DamagedAudio { damage: AudioDamage::Unreadable },
            },
            SkippedFile {
                relative_path: "Album.cue".to_string(),
                file: version("Album.cue", 200),
                role: ProposedRole::Cue,
            },
            SkippedFile {
                relative_path: "Scans/back.jpg".to_string(),
                file: version("Scans/back.jpg", 8),
                role: ProposedRole::Image,
            },
            SkippedFile {
                relative_path: "front.jpg".to_string(),
                file: version("front.jpg", 4),
                role: ProposedRole::Image,
            },
        ],
        tags: Some(SkippedTags {
            album_title: "Album Title".to_string(),
            artist: Some(bae_types::credits::CreditLine::of_name("Artist Name")),
        }),
    };
    let key = invalid.key();
    let generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    tables
        .save_folder_scan_item(&root, generation, &ScanItem::Invalid(invalid.clone()))
        .await
        .unwrap();
    tables.finish_folder_scan(&root, generation, None).await.unwrap();
    let mut selecting = request(TriageTab::Skipped).await;
    selecting.selected.push(key.clone());

    let list = import_list.load_import_list_read(selecting).await.unwrap();
    let listed: Vec<_> = list
        .windows
        .iter()
        .flat_map(|window| window.rows.iter().map(|(item, _key)| item))
        .filter_map(|item| match item {
            ImportListItem::Invalid { row } => Some(row.clone()),
            _ => None,
        })
        .collect();
    let row = bae_import_base::triage::InvalidRow {
        candidate_key: key.clone(),
        folder: folder.clone(),
        folder_name: "Half Copied".to_string(),
        watched_folder_path: root.clone(),
        separable: false,
        reason: bae_import_base::InvalidReason::DamagedAudio { count: 1 },
        tags: Some(SkippedTags {
            album_title: "Album Title".to_string(),
            artist: Some(bae_types::credits::CreditLine::of_name("Artist Name")),
        }),
        cover: Some(bae_import_base::CoverImageSource::Import(
            bae_import_base::ImportPicture::Folder { file: version("front.jpg", 4) },
        )),
    };
    assert_eq!(listed, std::slice::from_ref(&row));
    assert_eq!(list.selection.count, 1, "the list selects the folder like any row");

    let loaded = tables
        .load_invalid_row(&key)
        .await
        .unwrap()
        .expect("the key names a folder that failed validation");
    assert_eq!(loaded, row);
    let generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    let again = tables
        .save_folder_scan_item(&root, generation, &ScanItem::Invalid(invalid))
        .await
        .unwrap()
        .expect("the scan entry is written");
    assert!(!again.changed(), "the folder read the same is stored unchanged");
}

/// A stored draft that cannot be drawn over its folder's audio fails the
/// pane's read as the import's own failure, not as the store's.
#[tokio::test]
async fn a_draft_that_cannot_be_drawn_fails_the_pane_as_the_import() {
    let (db, tmp, root) = watched_root_over(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    let candidate = scanned(&db, &root, "Album").await;
    bae_import_tables::ImportTables::plant_draft_tracks_on_file_for_test(
        tmp.path(),
        "elsewhere.flac",
    )
    .await;

    let error = import_list
        .load_import_candidate(&bae_import_base::CandidateKey::folder(&candidate.path))
        .await
        .expect_err("a track over a file the folder does not hold is not drawn");

    assert!(matches!(error, bae_import_base::ImportError::Internal { .. }), "{error:?}");
}

/// The folder check the pane states beside Import follows the validity the
/// draft's write stored, not a second judgement of the fields at read time.
#[tokio::test]
async fn pane_folder_check_reads_the_stored_draft_validity() {
    let (db, tmp, root) = watched_root_over(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    let (candidate, _) = scanned_with_a_ruled_out_verdict(&db, &root).await;
    let hash = candidate.files.content_hash();
    PaneControls::of(&db, &candidate)
        .type_field(&hash, bae_import_base::CandidateEditField::AlbumYear, "not a year")
        .await
        .unwrap();
    let folder_check = |import_list: &ImportList| {
        let import_list = import_list.clone();
        let key = bae_import_base::CandidateKey::folder(&candidate.path);
        async move {
            let detail = import_list.load_import_candidate(&key).await.unwrap().expect("the pane");
            let crate::CandidatePanePlacement::Pending { folder_check } = &detail.placement else {
                panic!("a typed draft is pending, got {:?}", detail.placement);
            };
            folder_check.clone()
        }
    };
    assert!(
        folder_check(&import_list).await.is_some(),
        "a year that does not parse leaves the draft invalid, and the pane says so"
    );

    bae_import_tables::ImportTables::plant_draft_valid_for_test(tmp.path()).await;

    assert_eq!(
        folder_check(&import_list).await,
        None,
        "the pane reads the validity the draft row stores"
    );
}

/// Every state of a folder this device did not import holds a draft row, so
/// the pane never builds a draft from the files: a state with none is a
/// damaged row, and the pane refuses to read it.
#[tokio::test]
async fn pane_reads_no_draft_from_files() {
    let (db, tmp, root) = watched_root_over(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    let (candidate, _) = scanned_with_a_ruled_out_verdict(&db, &root).await;
    let key = bae_import_base::CandidateKey::folder(&candidate.path);
    assert!(import_list.load_import_candidate(&key).await.unwrap().is_some(), "the pane reads");

    bae_import_tables::ImportTables::plant_missing_drafts_for_test(tmp.path()).await;

    let refused = import_list.load_import_candidate(&key).await.expect_err("the pane has no draft");
    assert!(refused.to_string().contains("import_candidate_edit"), "{refused}");
}

/// The pane's head draws the rate of a folder's signals and none of their
/// catalog numbers or text lines, so coven reruns its read when neither
/// changes.
#[tokio::test]
async fn the_pane_s_read_holds_no_text_of_its_candidate_s_signals() {
    let (db, _temp) = empty_db(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    let tables = bae_import_tables::ImportTables::new(db.clone());
    let root = &bae_import_base::watched_path::host_root("/music");
    tables.add_watched_import_folder(root).await.unwrap();
    let generation =
        tables.begin_folder_scan(root, bae_import_base::VolumeKind::Local).await.unwrap();
    let key = bae_import_base::CandidateKey::folder(&folder_below(root, "shown"));
    let candidate = key_candidate(root, &key);
    tables
        .save_folder_scan_item(root, generation, &ScanItem::Valid(candidate.clone()))
        .await
        .unwrap();
    tables.finish_folder_scan(root, generation, None).await.unwrap();
    let hash = candidate.files.content_hash();
    let mut row = new_candidate_row(&hash, &candidate.path, &verdict("shown-release", None));
    row.candidate_key = candidate.key();
    let mut signals = sample_signals().into_signals();
    signals.origin.not_cd_rate = Some(96_000);
    signals.text = bae_identify::signals::TextSignal::Settled {
        catalogs: vec!["CAT-1".to_string()],
        free_text: Vec::new(),
    };
    signals.text_pool = vec![bae_identify::signals::TextLine {
        text: "Label One Records".to_string(),
        origin: bae_identify::signals::TextOrigin::Artwork,
    }];
    row.signals =
        bae_identify::signals::SettledSignals::of(signals).expect("no signal is still scanning");
    assert!(tables.store_verdict(&row, &coven::UuidIds).await.unwrap());
    let mut live = import_list.follow_pane_head(Some(key));
    let detail =
        live.next_inline().await.expect("the query stays open").result.unwrap().expect("listed");
    assert_eq!(detail.not_cd_rate, Some(96_000), "the stored signals' rate reads back");

    bae_import_tables::import_state::tests::delete_text_lines(&db, &hash).await;
    assert!(!live.is_marked_for_rerun(), "the pane reads none of its candidate's text lines");

    bae_import_tables::import_state::tests::delete_catalog_numbers(&db, &hash).await;
    assert!(!live.is_marked_for_rerun(), "the pane reads none of its candidate's catalog numbers");
}
