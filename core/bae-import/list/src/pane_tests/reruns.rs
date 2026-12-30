//! A write to another folder's rows reruns none of the pane's reads of its
//! candidate.

use super::*;
use bae_import_base::folder_scanner::{CandidateFile, FileRole, ScannedFile};
use bae_import_tables::tests::folder_below;

/// The pane reads only its candidate's rows, so coven reruns its read for a
/// write to that candidate and for no write of another folder the scan finds,
/// with its own files, state and draft.
#[tokio::test]
async fn a_scan_of_another_folder_leaves_the_pane_s_read_unmarked() {
    let (db, _temp) = empty_db(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    let tables = bae_import_tables::ImportTables::new(db.clone());
    let root = &bae_import_base::watched_path::host_root("/music");
    tables.add_watched_import_folder(root).await.unwrap();
    let generation =
        tables.begin_folder_scan(root, bae_import_base::VolumeKind::Local).await.unwrap();
    let folder = |name: &str| {
        let key = bae_import_base::CandidateKey::folder(&folder_below(root, name));
        (ScanItem::Valid(key_candidate(root, &key)), key)
    };
    let (shown, key) = folder("shown");
    tables.save_folder_scan_item(root, generation, &shown).await.unwrap();
    let mut live = import_list.follow_pane_head(Some(key.clone()));
    live.next_inline().await.expect("the query stays open").result.unwrap().expect("listed");

    let (other, _) = folder("other");
    tables.save_folder_scan_item(root, generation, &other).await.unwrap();
    assert!(!live.is_marked_for_rerun(), "the scan wrote none of the pane's candidate's rows");

    tables.set_import_candidate_skipped(&key.test_folder(), true).await.unwrap();
    assert!(live.is_marked_for_rerun(), "skipping the pane's candidate changes what it reads");
}

/// The head, the draft's summary, its tracks, the files no track plays, the
/// album artists, the filed album, the images and the left-out audio read only
/// their candidate's rows, so coven reruns none of them for a write of another
/// folder the scan finds, in a new library and in one opened again with the
/// statistics SQLite gathered as it closed.
/// Each folder is an album of twelve files: coven's check of a write takes more
/// steps the more rows the check reads, and it reads other rows by SQLite's
/// statistics.
#[tokio::test]
async fn a_scan_of_other_folders_leaves_eight_pane_reads_unmarked() {
    let temp = bae_util::test_files::TestFolder::new();
    let clock: coven::ClockRef = std::sync::Arc::new(coven::FixedClock::new(fixed_now().into()));
    let root = &bae_import_base::watched_path::host_root("/music");
    let (shown, key) = album(root, "shown", 12, 1, 0);

    let sources = bae_store::TestSources::on(&clock);
    let (installation, handle) = bae_store::test_fixtures::kept_store::blank_store_in(
        crate::TEST_SCHEMA,
        temp.path(),
        &sources,
        |builder| builder,
    )
    .await;
    let id = handle.store_id();
    let db = bae_store::test_devices::store_under(handle, clock.clone());
    let tables = bae_import_tables::ImportTables::new(db.clone());
    tables.add_watched_import_folder(root).await.unwrap();
    let generation =
        tables.begin_folder_scan(root, bae_import_base::VolumeKind::Local).await.unwrap();
    tables.save_folder_scan_item(root, generation, &shown).await.unwrap();
    let reads = follow_pane_reads(&db, &key).await;
    for other in 1..=OTHER_FOLDERS {
        let (item, _) = album(root, &format!("other {other}"), 12, 1, other);
        tables.save_folder_scan_item(root, generation, &item).await.unwrap();
        assert_eq!(marked(&reads), [""; 0], "folder {other} is not the pane's candidate");
    }
    drop(reads);
    db.close().await.unwrap();
    drop((tables, db));

    let handle = bae_store::configure_store(sources.builder(&installation), crate::TEST_SCHEMA)
        .open(id, |_| ())
        .await
        .unwrap();
    let db = bae_store::test_devices::store_under(handle, clock);
    let tables = bae_import_tables::ImportTables::new(db.clone());
    let generation =
        tables.begin_folder_scan(root, bae_import_base::VolumeKind::Local).await.unwrap();
    let reads = follow_pane_reads(&db, &key).await;
    let (item, _) = album(root, "found after the reopen", 12, 1, OTHER_FOLDERS + 1);
    tables.save_folder_scan_item(root, generation, &item).await.unwrap();
    assert_eq!(marked(&reads), [""; 0], "the new folder is not the pane's candidate");

    let (rescanned, _) = album(root, "shown", 13, 2, 0);
    tables.save_folder_scan_item(root, generation, &rescanned).await.unwrap();
    assert_eq!(
        marked(&reads),
        reads.each_ref().map(|(name, _)| *name),
        "the scan found another track and another image in the pane's candidate"
    );
}

/// The folders the scan writes beside the pane's before the library closes:
/// enough that coven keeps statistics of their files, units and draft tracks,
/// and that a check reading a row of each draft track passes its step limit.
const OTHER_FOLDERS: u64 = 30;

/// A folder under `root` of `tracks` audio files, `images` images and a rip log,
/// and its key. `number` is in the files' names and sets their sizes, so that
/// folders of different numbers share no file name and hash apart.
pub(super) fn album(
    root: &std::path::Path,
    name: &str,
    tracks: u64,
    images: u64,
    number: u64,
) -> (ScanItem, bae_import_base::CandidateKey) {
    let key = bae_import_base::CandidateKey::folder(&folder_below(root, name));
    let mut candidate = key_candidate(root, &key);
    let file =
        |name: String, size: u64| ScannedFile::new(key.test_folder().join(&name), name, size, 1);
    let audio = (1..=tracks).map(|track| CandidateFile {
        file: file(format!("{number}-{track:02}.flac"), 100 * (number + 1) + track)
            .with_test_flac_audio(),
        role: FileRole::Audio,
    });
    let artwork = (1..=images).map(|image| CandidateFile {
        file: file(format!("{number}-{image:02}.jpg"), 100 * (number + 1) + tracks + image),
        role: FileRole::Artwork,
    });
    let log = CandidateFile {
        file: file(format!("{number}.log"), 100 * (number + 1) + tracks + images + 1),
        role: FileRole::Document(bae_import_base::document_reading::Document::RipLog(Some(
            bae_import_base::document_reading::LogReading::WithoutContents {
                accuraterip_found: false,
            },
        ))),
    };
    candidate.files.files = audio.chain(artwork).chain([log]).collect();
    (ScanItem::Valid(candidate), key)
}

/// One of the pane's reads by its name, followed for how many rows it reads.
type FollowedRead = (&'static str, crate::pane::CandidatePartFollow<usize>);

/// Follow the reads of the candidate at `key`, a folder of twelve tracks, one
/// image and a rip log, once each has read it.
async fn follow_pane_reads(
    db: &bae_store::Store,
    key: &bae_import_base::CandidateKey,
) -> [FollowedRead; 8] {
    [
        follow_rows::<PaneHeadParams, _>("head", db, key, 1).await,
        follow_rows::<PaneSummaryParams, _>("summary", db, key, 1).await,
        follow_rows::<PaneTracksParams, _>("tracks", db, key, 12).await,
        follow_rows::<PaneUnplayedFilesParams, _>("unplayed files", db, key, 1).await,
        follow_rows::<PaneAlbumArtistsParams, _>("album artists", db, key, 0).await,
        follow_rows::<PaneImagesParams, _>("images", db, key, 1).await,
        follow_rows::<PaneFiledAlbumParams, _>("filed album", db, key, 1).await,
        follow_rows::<PaneLeftOutParams, _>("left-out audio", db, key, 0).await,
    ]
}

/// Follow the read `Q` of the candidate at `key` under `name`, once its first
/// run read `expected` rows.
async fn follow_rows<Q, Row>(
    name: &'static str,
    db: &bae_store::Store,
    key: &bae_import_base::CandidateKey,
    expected: usize,
) -> FollowedRead
where
    Q: coven::LiveReads<Rows = Vec<Row>> + for<'k> From<&'k Option<bae_import_base::CandidateKey>>,
{
    let mut live =
        crate::pane::follow_candidate::<Q, _>(db, Some(key.clone()), |rows| Ok(rows.len()));
    let rows = live.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(rows, expected, "the rows of the {name}");
    (name, live)
}

/// The names of the reads that a write has marked for a rerun.
fn marked(reads: &[FollowedRead]) -> Vec<&'static str> {
    reads.iter().filter(|(_, live)| live.is_marked_for_rerun()).map(|(name, _)| *name).collect()
}

/// What another folder's identification stores in the tables that hold a
/// verdict's ledger, its failures and its text lines — a ledger row, an ISRC, an
/// offered catalog number, a provider, a failure and a text line — is no row of
/// the pane's candidate, so coven reruns the pane's read for none of it.
#[tokio::test]
async fn a_verdict_stored_for_another_folder_leaves_the_pane_s_read_unmarked() {
    use bae_identify::{
        CatalogCandidateView, CatalogStepView, DiscIdRow, DiscIdStepView, IdentifyRunView,
        IsrcStepView, LookupView, ProviderCell, SearchStepView, SignalValueRow,
    };

    let (db, _temp) = empty_db(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    let tables = bae_import_tables::ImportTables::new(db.clone());
    let root = &bae_import_base::watched_path::host_root("/music");
    tables.add_watched_import_folder(root).await.unwrap();
    let generation =
        tables.begin_folder_scan(root, bae_import_base::VolumeKind::Local).await.unwrap();
    let mut candidates = Vec::new();
    for name in ["shown", "other"] {
        // Folders whose files hash apart: two folders that share a content hash
        // share their state rows, so a write for one is a write for the other.
        let key = bae_import_base::CandidateKey::folder(&folder_below(root, name));
        let candidate = key_candidate(root, &key);
        tables
            .save_folder_scan_item(root, generation, &ScanItem::Valid(candidate.clone()))
            .await
            .unwrap();
        candidates.push(candidate);
    }
    tables.finish_folder_scan(root, generation, None).await.unwrap();
    assert_ne!(candidates[0].files.content_hash(), candidates[1].files.content_hash());
    let [shown, other] = &candidates[..] else { unreachable!("two candidates") };
    save_verdict_with_ledger(&db, shown, "shown-release", Some(sample_ledger())).await;
    let mut live = import_list.follow_pane_head(Some(shown.key()));
    live.next_inline().await.expect("the query stays open").result.unwrap().expect("listed");

    let found = LookupView::answered(&vec![sample_match()]);
    let ledger = IdentifyRunView {
        providers: vec![LookupCatalog::MusicBrainz],
        disc_id: DiscIdStepView::Read {
            discs: vec![DiscIdRow { disc_id: "disc-1".to_string(), lookup: found }],
        },
        barcode: bae_identify::BarcodeStepView::Absent,
        catalog: CatalogStepView::Numbers {
            scanning: false,
            rows: vec![SignalValueRow {
                value: "CAT-1".to_string(),
                excluded: false,
                cells: vec![ProviderCell {
                    source: LookupCatalog::MusicBrainz,
                    lookup: LookupView::NoMatch,
                }],
            }],
            candidates: vec![CatalogCandidateView { value: "CAT-9".to_string() }],
            candidate_count: 1,
        },
        isrc: IsrcStepView::Read {
            shown: "USAAA0000001".to_string(),
            more_count: 0,
            isrcs: vec!["USAAA0000001".to_string()],
            // A release the findings do not list, so the verdict stores it as
            // an unlisted match that only this cell shows.
            lookup: LookupView::answered(&vec![bae_catalogs::search::MetadataResult {
                release_id: "rel-unlisted".to_string(),
                ..sample_match()
            }]),
        },
        search: SearchStepView::NotNeeded,
        artwork_image: None,
    };
    let verdict = TerminalVerdict::Failed {
        failures: vec![bae_identify::IdentifyFailure::DiscId(bae_catalogs::LookupFailure::Timeout)],
        findings: sample_findings(),
        track_count: 11,
        ledger: Some(ledger),
    };
    let mut row = new_candidate_row(&other.files.content_hash(), &other.path, &verdict);
    row.candidate_key = other.key();
    let signals = bae_identify::signals::Signals {
        pane: bae_identify::signals::PaneSignals {
            origin: bae_catalogs::AudioOrigin::default(),
            disc_id: bae_identify::signals::DiscIdSignal::Computed {
                discs: vec![bae_identify::signals::ComputedDiscId {
                    disc_id: "disc-1".to_string(),
                    source_file: Some("rip.log".to_string()),
                }],
            },
            barcode: bae_identify::signals::BarcodeSignal::Settled {
                codes: vec![bae_identify::signals::SourcedValue {
                    value: "0123456789012".to_string(),
                    origin_path: Some("back.jpg".to_string()),
                }],
            },
            text: bae_identify::signals::TextSignal::Settled {
                catalogs: vec!["CAT-1".to_string()],
                free_text: vec!["Some Words".to_string()],
            },
            isrcs: vec!["USAAA0000001".to_string()],
            track_titles: vec!["Track One".to_string()],
        },
        text_pool: vec![bae_identify::signals::TextLine {
            text: "Label One Records".to_string(),
            origin: bae_identify::signals::TextOrigin::Artwork,
        }],
    };
    row.signals =
        bae_identify::signals::SettledSignals::of(signals).expect("no signal is still scanning");
    assert!(tables.store_verdict(&row, &coven::UuidIds).await.unwrap());
    assert!(
        !live.is_marked_for_rerun(),
        "the verdict's ledger, failures and text lines are another folder's rows"
    );

    let TerminalVerdict::Found { mut findings, track_count, ledger } =
        crate::tests::verdict("shown-again", None)
    else {
        unreachable!("verdict builds a found verdict");
    };
    findings.medium_conflict = Some(bae_identify::MediumConflict::NotCdAudio);
    store_verdict(&db, shown, TerminalVerdict::Found { findings, track_count, ledger }).await;
    assert!(live.is_marked_for_rerun(), "the pane's own candidate's verdict changes what it reads");
}
