//! What each part of the pane reads for one candidate, through the domains'
//! own writes: the folder's counts and audio, the library albums that hold
//! the linked release, the album an import files under, the failures the
//! pane says in lines of their own, and the catalog covers the candidate
//! offers.

use super::*;
use bae_catalogs::catalog::Catalog;
use bae_catalogs::records::{LookupRef, MetadataRef, ReleaseRecord};
use bae_import_tables::tests::candidate_with;
use bae_import_tables::tests::folder_below;

/// The release `mb-linked`, which MusicBrainz files under the group
/// `mb-group` and whose document says the Cover Art Archive serves its
/// front.
fn linked_release() -> bae_catalogs::source_release::SourceRelease {
    let mut release = musicbrainz_release("mb-linked", "Linked Album");
    release["release-group"] = serde_json::json!({ "id": "mb-group" });
    release["cover-art-archive"] = serde_json::json!({
        "count": 1, "artwork": true, "front": true, "back": false, "darkened": false
    });
    bae_catalogs::payloads::ReleasePayloads::for_test(
        LookupRef::new(LookupCatalog::MusicBrainz, "mb-linked"),
        release.to_string(),
        Vec::new(),
    )
    .extract()
    .unwrap()
}

/// A scanned folder linked to `mb-linked`, its draft read from that release.
async fn linked(
    db: &Store,
    root: &std::path::Path,
) -> bae_import_base::folder_scanner::FolderCandidate {
    let candidate = scanned(db, root, "Album").await;
    link(db, &candidate).await;
    candidate
}

/// Reads `candidate`'s draft from a release the linked release is, and links
/// the candidate to it.
async fn link(db: &Store, candidate: &bae_import_base::folder_scanner::FolderCandidate) {
    let tables = bae_import_tables::ImportTables::new(db.clone());
    let hash = candidate.files.content_hash();
    tables.save_source_release(&linked_release()).await.unwrap();
    let record = LookupRef::new(LookupCatalog::MusicBrainz, "mb-linked");
    let draft = tables.load_import_candidate_pane_rows(&hash).await.unwrap().draft.release_edit();
    tables
        .replace_metadata(
            &hash,
            &candidate.key(),
            &draft,
            Some(&MetadataProvenance::ExternalRelease { record: record.clone() }),
            &[],
        )
        .await
        .unwrap();
    tables
        .replace_link(
            &hash,
            Some(&bae_import_base::ReleaseLink::Pressing(bae_identify::PressingLink {
                record,
                partners: vec![],
            })),
            &[],
        )
        .await
        .unwrap();
}

/// A library album titled `title`, made at `created_at`, holding one release
/// that `record` describes.
async fn library_album(
    db: &Store,
    title: &str,
    created_at: &str,
    record: ReleaseRecord,
) -> bae_records::DbAlbum {
    let records = bae_records::test_fixtures::test_records(db);
    let created_at = bae_util::timestamp::parse_rfc3339(created_at).unwrap();
    let album = bae_records::DbAlbum {
        id: bae_util::test_ids::test_uuid(title),
        title: title.to_string(),
        year: None,
        is_compilation: false,
        created_at,
    };
    records.insert_album(&album).await.unwrap();
    let release = bae_records::DbRelease {
        id: bae_util::test_ids::test_uuid(&format!("{title} release")),
        album_id: album.id.clone(),
        release_name: None,
        pressing: bae_types::pressing::Pressing::blank(),
        source_folder_name: None,
        album_loudness_lufs: None,
        album_peak_linear: None,
        created_at,
    };
    records.insert_release(&release).await.unwrap();
    records.insert_release_records(&release.id, &[record]).await.unwrap();
    album
}

/// A MusicBrainz pressing `key` of the group `mb-group`.
fn group_pressing(key: &str) -> ReleaseRecord {
    ReleaseRecord::stored(
        &MetadataRef::new(Catalog::MusicBrainz, key).unwrap(),
        Some("mb-group".to_string()),
    )
}

async fn pane_draft(
    db: &Store,
    candidate: &bae_import_base::folder_scanner::FolderCandidate,
) -> crate::CandidateDraftPane {
    crate::ImportList::new(db.clone())
        .load_import_candidate(&candidate.key())
        .await
        .unwrap()
        .expect("the scanned candidate has a pane")
        .draft()
        .expect("a candidate not imported holds a draft")
        .clone()
}

/// A candidate has artwork to pick from when it is linked to a release, when
/// its folder has an image, or when its audio embeds a picture.
#[tokio::test]
async fn the_pane_says_whether_there_is_artwork_to_pick_from() {
    use bae_import_base::file_tag_snapshot::{
        EmbeddedPictureFact, FileObservation, FilePictureFact, FileTagFact, FileTagSnapshot,
        FileTags, TagReading,
    };
    use bae_import_base::folder_scanner::{CandidateFile, CategorizedFiles, FileRole, ScannedFile};
    let (db, _tmp, root) = watched_root_over(crate::TEST_SCHEMA).await;
    let tables = bae_import_tables::ImportTables::new(db.clone());
    // Each folder's audio has a name of its own, so no two share a draft.
    let folder = |name: &str, image: Option<&str>| {
        let path = folder_below(&root, name);
        let audio = format!("{name}.flac");
        let mut files = vec![CandidateFile {
            file: ScannedFile::new(path.join(&audio), audio, 1_000, 1).with_test_flac_audio(),
            role: FileRole::Audio,
        }];
        files.extend(image.map(|image| CandidateFile {
            file: ScannedFile::new(path.join(image), image.to_string(), 1_000, 1),
            role: FileRole::Artwork,
        }));
        candidate_with(
            &root,
            name,
            CategorizedFiles { files, parts: Vec::new() },
            bae_import_base::folder_scanner::ReleaseFileScope::Recursive,
        )
    };
    let bare = folder("Bare", None);
    let linked = folder("Linked", None);
    let pictured = folder("Pictured", Some("cover.jpg"));
    let embedded = folder("Embedded", None);
    tables.add_watched_import_folder(&root).await.unwrap();
    let generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    for candidate in [&bare, &linked, &pictured, &embedded] {
        tables
            .save_folder_scan_item(&root, generation, &ScanItem::Valid(candidate.clone()))
            .await
            .unwrap();
    }
    tables.finish_folder_scan(&root, generation, None).await.unwrap();

    link(&db, &linked).await;
    let hash = embedded.files.content_hash();
    let picture = EmbeddedPictureFact::test_jpeg(vec![1, 2, 3, 4]);
    let snapshot = FileTagSnapshot {
        scan_generation: generation,
        file_edit_revision: 0,
        files: vec![FileTagFact {
            pictures: vec![FilePictureFact {
                hash: picture.hash.clone(),
                picture_type: bae_catalogs::remote_image::CoverImageType::Front,
            }],
            observation: FileObservation {
                relative_path: "Embedded.flac".to_string(),
                size: 1_000,
                modified_at_ns: 1,
            },
            tags: TagReading::Stated(FileTags::untagged()),
        }],
        pictures: vec![picture],
    };
    let draft = tables.load_import_candidate_pane_rows(&hash).await.unwrap().draft;
    tables
        .apply_file_metadata(
            &embedded.key(),
            &bae_import_tables::preparations::CandidateAsRead {
                content_hash: hash,
                file_edit_revision: 0,
                metadata_revision: 0,
            },
            &snapshot,
            &draft,
            None,
        )
        .await
        .unwrap();

    assert!(!pane_draft(&db, &bare).await.has_cover_options);
    assert!(pane_draft(&db, &linked).await.has_cover_options);
    assert!(pane_draft(&db, &pictured).await.has_cover_options);
    assert!(pane_draft(&db, &embedded).await.has_cover_options);
}

/// The pane counts the tracks, totals their length and summarizes the audio
/// of the files the scan stored, and the cover picker lists the folder's
/// images it can show.
#[tokio::test]
async fn the_pane_counts_and_summarizes_the_folder_s_files() {
    use bae_import_base::folder_scanner::{CandidateFile, CategorizedFiles, FileRole, ScannedFile};
    let (db, _tmp, root) = watched_root_over(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    let tables = bae_import_tables::ImportTables::new(db.clone());
    let folder = folder_below(&root, "Album");
    let file = |name: &str, role: FileRole| CandidateFile {
        file: ScannedFile::new(folder.join(name), name.to_string(), 1_000, 1),
        role,
    };
    let audio = |name: &str| CandidateFile {
        file: ScannedFile::new(folder.join(name), name.to_string(), 1_000, 1)
            .with_test_flac_audio(),
        role: FileRole::Audio,
    };
    let candidate = candidate_with(
        &root,
        "Album",
        CategorizedFiles {
            files: vec![
                audio("01.flac"),
                audio("02.flac"),
                file("booklet.bmp", FileRole::Artwork),
                file("cover.jpg", FileRole::Artwork),
                file("drawing.svg", FileRole::Artwork),
                file("notes.txt", FileRole::Other),
                file("scan.webp", FileRole::Artwork),
            ],
            parts: Vec::new(),
        },
        bae_import_base::folder_scanner::ReleaseFileScope::Recursive,
    );
    tables.add_watched_import_folder(&root).await.unwrap();
    let generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    tables
        .save_folder_scan_item(&root, generation, &ScanItem::Valid(candidate.clone()))
        .await
        .unwrap();
    tables.finish_folder_scan(&root, generation, None).await.unwrap();

    let detail = import_list
        .load_import_candidate(&candidate.key())
        .await
        .unwrap()
        .expect("the scanned candidate has a pane");

    let draft = detail.draft().expect("the candidate holds a draft");
    assert_eq!(draft.track_count, 2);
    // The tally sums the two five-second tracks.
    assert_eq!(
        draft.release_lines.as_ref().and_then(|lines| lines.length),
        bae_util::duration::DurationUnits::from_millis(10_000)
    );
    assert_eq!(
        draft.source_audio,
        Some(bae_records::source_audio::SourceAudioSummary::Uniform {
            descriptor: bae_records::source_audio::SourceAudioDescriptor {
                layout: bae_records::source_audio::SourceAudioLayout::File,
                format: bae_types::audio_format::AudioFormat {
                    codec: "FLAC".to_string(),
                    sample_rate_hz: 44_100,
                    bits_per_sample: Some(16),
                    bitrate_kbps: None,
                    channels: 2,
                },
            },
        })
    );
    assert!(draft.has_cover_options);
    assert_eq!(
        draft
            .mapping
            .images
            .iter()
            .flatten()
            .map(|image| image.file_id.as_str())
            .collect::<Vec<_>>(),
        vec!["booklet.bmp", "cover.jpg", "drawing.svg", "scan.webp"]
    );
    // The files no track plays from are the images the picker cannot show and
    // the document; the audio and the images the gallery shows are not among
    // them.
    let unplayed = draft
        .mapping
        .files
        .iter()
        .flatten()
        .map(|row| match row {
            bae_import_base::MappingFileRow::File(file) => file.file_id.as_str(),
            bae_import_base::MappingFileRow::Sheet(sheet) => sheet.sheet_id.as_str(),
        })
        .collect::<Vec<_>>();
    assert_eq!(unplayed, vec!["booklet.bmp", "drawing.svg", "notes.txt"]);
}

/// The pane summarizes a folder whose audio files disagree by naming each
/// fact they disagree on, with the values in the order the files show them.
#[tokio::test]
async fn the_pane_summarizes_audio_files_that_disagree() {
    use bae_import_base::folder_scanner::{CandidateFile, CategorizedFiles, FileRole, ScannedFile};
    let (db, _tmp, root) = watched_root_over(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    let tables = bae_import_tables::ImportTables::new(db.clone());
    let folder = folder_below(&root, "Album");
    let flac = CandidateFile {
        file: ScannedFile::new(folder.join("01.flac"), "01.flac".to_string(), 1_000, 1)
            .with_test_flac_audio(),
        role: FileRole::Audio,
    };
    let mut mp3 = ScannedFile::new(folder.join("02.mp3"), "02.mp3".to_string(), 1_000, 1);
    mp3.source_audio = Some(bae_import_base::folder_scanner::ScannedAudio {
        content_type: bae_util::content_type::ContentType::Mp3,
        container: bae_util::audio_container::AudioContainer::Mp3,
        duration_ms: 3_000,
        format: bae_types::audio_format::AudioFormat {
            codec: bae_util::content_type::ContentType::Mp3.display_name().to_string(),
            sample_rate_hz: 48_000,
            bits_per_sample: None,
            bitrate_kbps: Some(320),
            channels: 2,
        },
    });
    let candidate = candidate_with(
        &root,
        "Album",
        CategorizedFiles {
            files: vec![flac, CandidateFile { file: mp3, role: FileRole::Audio }],
            parts: Vec::new(),
        },
        bae_import_base::folder_scanner::ReleaseFileScope::Recursive,
    );
    tables.add_watched_import_folder(&root).await.unwrap();
    let generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    tables
        .save_folder_scan_item(&root, generation, &ScanItem::Valid(candidate.clone()))
        .await
        .unwrap();
    tables.finish_folder_scan(&root, generation, None).await.unwrap();

    let detail = import_list
        .load_import_candidate(&candidate.key())
        .await
        .unwrap()
        .expect("the scanned candidate has a pane");

    use bae_records::source_audio::{SourceAudioDifference, SourceAudioSummary};
    assert_eq!(
        detail.draft().expect("the candidate holds a draft").source_audio,
        Some(SourceAudioSummary::Mixed {
            differences: vec![
                SourceAudioDifference::Codec {
                    codecs: vec!["FLAC".to_string(), "MP3".to_string()]
                },
                SourceAudioDifference::SampleRate { sample_rates_hz: vec![44_100, 48_000] },
            ],
        })
    );
}

/// The pane says which library albums hold the linked release: the album
/// holding a copy of the pressing first, then the albums holding another
/// pressing of its group.
#[tokio::test]
async fn the_pane_lists_the_library_albums_holding_the_linked_release() {
    let (db, _tmp, root) = watched_root_over(crate::TEST_SCHEMA).await;
    let candidate = linked(&db, &root).await;
    assert_eq!(
        pane_draft(&db, &candidate).await.picked_library_status,
        Some(bae_records::LibraryStatus { release_id: "mb-linked".to_string(), albums: vec![] }),
        "the library holds nothing of the group yet"
    );

    let sibling =
        library_album(&db, "Sibling Album", "2020-01-01T00:00:00Z", group_pressing("mb-other"))
            .await;
    let copy =
        library_album(&db, "Copy Album", "2021-01-01T00:00:00Z", group_pressing("mb-linked")).await;

    assert_eq!(
        pane_draft(&db, &candidate).await.picked_library_status,
        Some(bae_records::LibraryStatus {
            release_id: "mb-linked".to_string(),
            albums: vec![
                bae_records::LibraryAlbumMatch {
                    album_id: copy.id,
                    album_title: copy.title,
                    holds_release: true,
                },
                bae_records::LibraryAlbumMatch {
                    album_id: sibling.id,
                    album_title: sibling.title,
                    holds_release: false,
                },
            ],
        })
    );
}

/// With nothing picked, an import files under the album the linked release's
/// records name: one holding a copy of the pressing over one holding another
/// pressing of its group, and a new album while the library holds neither.
#[tokio::test]
async fn the_pane_names_the_album_the_linked_release_s_records_name() {
    let (db, _tmp, root) = watched_root_over(crate::TEST_SCHEMA).await;
    let candidate = linked(&db, &root).await;
    let named = |album: &bae_records::DbAlbum| bae_import_base::DraftAlbum::Named {
        album_id: album.id.clone(),
        line: bae_import_base::AlbumLine::TitleAlone { title: album.title.clone() },
    };
    assert_eq!(pane_draft(&db, &candidate).await.album, bae_import_base::DraftAlbum::New);

    let sibling =
        library_album(&db, "Sibling Album", "2020-01-01T00:00:00Z", group_pressing("mb-other"))
            .await;
    assert_eq!(pane_draft(&db, &candidate).await.album, named(&sibling));

    let copy =
        library_album(&db, "Copy Album", "2021-01-01T00:00:00Z", group_pressing("mb-linked")).await;
    assert_eq!(pane_draft(&db, &candidate).await.album, named(&copy));
}

/// A ledger whose Disc ID cell failed with HTTP 503 and whose Discogs cell
/// for catalog number AB-1 timed out.
fn failing_ledger() -> bae_identify::IdentifyRunView {
    use bae_catalogs::LookupFailure;
    bae_identify::IdentifyRunView {
        providers: vec![LookupCatalog::MusicBrainz],
        disc_id: bae_identify::DiscIdStepView::Read {
            discs: vec![bae_identify::DiscIdRow {
                disc_id: "disc-1".to_string(),
                lookup: bae_identify::LookupView::Failed {
                    failure: LookupFailure::Provider { status: Some(503) },
                },
            }],
        },
        barcode: bae_identify::BarcodeStepView::Absent,
        catalog: bae_identify::CatalogStepView::Numbers {
            scanning: false,
            rows: vec![bae_identify::SignalValueRow {
                value: "AB-1".to_string(),
                excluded: false,
                cells: vec![
                    bae_identify::ProviderCell {
                        source: LookupCatalog::MusicBrainz,
                        lookup: bae_identify::LookupView::NoMatch,
                    },
                    bae_identify::ProviderCell {
                        source: LookupCatalog::Discogs,
                        lookup: bae_identify::LookupView::Failed {
                            failure: LookupFailure::Timeout,
                        },
                    },
                ],
            }],
            candidates: Vec::new(),
            candidate_count: 0,
        },
        isrc: bae_identify::IsrcStepView::Absent,
        search: bae_identify::SearchStepView::NotNeeded,
    }
}

/// The pane shows a failed verdict's failures on lines of their own only when
/// no cell of its ledger shows them: the Disc ID lookup's failure and the
/// catalog number's are on their cells, and the cover's has no cell.
#[tokio::test]
async fn the_pane_says_only_the_failures_its_ledger_does_not_show() {
    use bae_catalogs::search::SourceFailure;
    use bae_catalogs::LookupFailure;
    use bae_identify::IdentifyFailure;
    let (db, _tmp, root) = watched_root_over(crate::TEST_SCHEMA).await;
    let candidate = scanned(&db, &root, "Album").await;
    let ledger = failing_ledger();
    let cover = IdentifyFailure::Cover(SourceFailure {
        source: Catalog::MusicBrainz,
        failure: LookupFailure::Network,
    });
    store_verdict(
        &db,
        &candidate,
        TerminalVerdict::Failed {
            failures: vec![
                IdentifyFailure::DiscId(LookupFailure::Provider { status: Some(503) }),
                // The same lookup failing in another way is a failure no cell shows.
                IdentifyFailure::DiscId(LookupFailure::Timeout),
                IdentifyFailure::Catalog(SourceFailure {
                    source: Catalog::Discogs,
                    failure: LookupFailure::Timeout,
                }),
                cover.clone(),
            ],
            findings: bae_identify::Findings::default(),
            track_count: 1,
            ledger: Some(ledger),
        },
    )
    .await;

    let detail = crate::ImportList::new(db.clone())
        .load_import_candidate(&candidate.key())
        .await
        .unwrap()
        .expect("the scanned candidate has a pane");

    let bae_identify::IdentifyStateView::Failed { failure_lines: Some(failure_lines), .. } =
        detail.resumed_identify_state
    else {
        panic!(
            "a failed verdict resumes failed with lines, got {:?}",
            detail.resumed_identify_state
        );
    };
    assert_eq!(failure_lines.all, vec![IdentifyFailure::DiscId(LookupFailure::Timeout), cover]);
}

/// A failed verdict whose ledger cells show every failure has no failure
/// lines, so the pane draws no lines and no Retry beneath its band.
#[tokio::test]
async fn a_verdict_whose_cells_show_every_failure_has_no_failure_lines() {
    use bae_catalogs::search::SourceFailure;
    use bae_catalogs::LookupFailure;
    use bae_identify::IdentifyFailure;
    let (db, _tmp, root) = watched_root_over(crate::TEST_SCHEMA).await;
    let candidate = scanned(&db, &root, "Album").await;
    store_verdict(
        &db,
        &candidate,
        TerminalVerdict::Failed {
            failures: vec![
                IdentifyFailure::DiscId(LookupFailure::Provider { status: Some(503) }),
                IdentifyFailure::Catalog(SourceFailure {
                    source: Catalog::Discogs,
                    failure: LookupFailure::Timeout,
                }),
            ],
            findings: bae_identify::Findings::default(),
            track_count: 1,
            ledger: Some(failing_ledger()),
        },
    )
    .await;

    let detail = crate::ImportList::new(db.clone())
        .load_import_candidate(&candidate.key())
        .await
        .unwrap()
        .expect("the scanned candidate has a pane");

    let bae_identify::IdentifyStateView::Failed { failure_lines, .. } =
        detail.resumed_identify_state
    else {
        panic!("a failed verdict resumes failed, got {:?}", detail.resumed_identify_state);
    };
    assert_eq!(failure_lines, None);
}

/// A failed verdict with no ledger has no cell that shows a failure, so the
/// pane names each catalog once for each way it failed. Below the offered
/// releases, the pane names the catalogs that failed the picked release's
/// fetches, then names
/// each other failed lookup once as a search with missing results, in the
/// order the run first hit each one.
#[tokio::test]
async fn the_pane_says_every_failure_of_a_verdict_with_no_ledger() {
    use bae_catalogs::search::SourceFailure;
    use bae_catalogs::LookupFailure;
    use bae_identify::{IdentifyFailure, LookupStep, MissingSearch};
    let (db, _tmp, root) = watched_root_over(crate::TEST_SCHEMA).await;
    let candidate = scanned(&db, &root, "Album").await;
    let failed = |source, failure| SourceFailure { source, failure };
    let cover = IdentifyFailure::Cover(failed(Catalog::MusicBrainz, LookupFailure::Network));
    let failures = vec![
        IdentifyFailure::Search(failed(Catalog::Discogs, LookupFailure::Network)),
        cover.clone(),
        IdentifyFailure::DiscId(LookupFailure::Timeout),
        IdentifyFailure::Search(failed(Catalog::Discogs, LookupFailure::Timeout)),
        IdentifyFailure::Pressing(failed(Catalog::MusicBrainz, LookupFailure::Network)),
    ];
    store_verdict(
        &db,
        &candidate,
        TerminalVerdict::Failed {
            failures: failures.clone(),
            findings: bae_identify::Findings::default(),
            track_count: 1,
            ledger: None,
        },
    )
    .await;

    let detail = crate::ImportList::new(db.clone())
        .load_import_candidate(&candidate.key())
        .await
        .unwrap()
        .expect("the scanned candidate has a pane");

    let bae_identify::IdentifyStateView::Failed { failure_lines: Some(failure_lines), .. } =
        detail.resumed_identify_state
    else {
        panic!(
            "a failed verdict resumes failed with lines, got {:?}",
            detail.resumed_identify_state
        );
    };
    assert_eq!(failure_lines.all, failures);
    let line = |source, failure| SourceFailure { source, failure };
    assert_eq!(
        failure_lines.catalogs,
        vec![
            line(Catalog::Discogs, LookupFailure::Network),
            line(Catalog::MusicBrainz, LookupFailure::Network),
            line(Catalog::MusicBrainz, LookupFailure::Timeout),
            line(Catalog::Discogs, LookupFailure::Timeout),
        ]
    );
    assert_eq!(
        failure_lines.pick_catalogs,
        Some(vec![line(Catalog::MusicBrainz, LookupFailure::Network)])
    );
    let missing = |step, catalog| MissingSearch { step, catalog };
    assert_eq!(
        failure_lines.missing_searches,
        vec![
            missing(LookupStep::TitleSearch, Catalog::Discogs),
            missing(LookupStep::DiscId, Catalog::MusicBrainz),
            missing(LookupStep::Pressing, Catalog::MusicBrainz),
        ]
    );
}

/// A failed verdict with no failed fetch of the picked release has no block
/// of pick failures, so the pane draws no such lines and no Retry for them.
#[tokio::test]
async fn a_verdict_with_no_failed_fetch_of_its_pick_has_no_pick_failures() {
    use bae_catalogs::LookupFailure;
    use bae_identify::IdentifyFailure;
    let (db, _tmp, root) = watched_root_over(crate::TEST_SCHEMA).await;
    let candidate = scanned(&db, &root, "Album").await;
    let failures = vec![IdentifyFailure::DiscId(LookupFailure::Timeout)];
    store_verdict(
        &db,
        &candidate,
        TerminalVerdict::Failed {
            failures: failures.clone(),
            findings: bae_identify::Findings::default(),
            track_count: 1,
            ledger: None,
        },
    )
    .await;

    let detail = crate::ImportList::new(db.clone())
        .load_import_candidate(&candidate.key())
        .await
        .unwrap()
        .expect("the scanned candidate has a pane");

    let bae_identify::IdentifyStateView::Failed { failure_lines: Some(failure_lines), .. } =
        detail.resumed_identify_state
    else {
        panic!(
            "a failed verdict resumes failed with lines, got {:?}",
            detail.resumed_identify_state
        );
    };
    assert_eq!(failure_lines.all, failures);
    assert_eq!(failure_lines.pick_catalogs, None);
}

/// A candidate offers the covers the linked release states, each with its
/// downscaled copies smallest first; it does not offer the group's front,
/// which nothing states, beside a stated one.
#[tokio::test]
async fn a_candidate_offers_the_covers_the_linked_release_states() {
    let (db, _tmp, root) = watched_root_over(crate::TEST_SCHEMA).await;
    let candidate = linked(&db, &root).await;
    let covers = bae_import_tables::ImportTables::new(db.clone())
        .catalog_covers_of(&candidate.key())
        .await
        .unwrap();

    let front = "https://coverartarchive.org/release/mb-linked/front";
    let image = bae_catalogs::remote_image::RemoteImageSet {
        url: front.to_string(),
        downscaled: [250, 500, 1200]
            .into_iter()
            .map(|max_edge| bae_catalogs::remote_image::DownscaledCopy {
                url: format!("{front}-{max_edge}"),
                max_edge,
            })
            .collect(),
    };
    assert_eq!(
        covers
            .into_iter()
            .map(|cover| (cover.image, cover.label, cover.source))
            .collect::<Vec<_>>(),
        vec![(
            image,
            bae_catalogs::remote_image::CoverLabel::Lead { release_group: false },
            Catalog::MusicBrainz,
        )]
    );
}

/// The pane reads only its candidate's rows, so coven reruns its read for no
/// write of another folder: the scan that finds it, the draft and the pressing
/// its pick stores, the failures of its import and of its pane's command, the
/// person's skip, and the release this device imports from it.
#[tokio::test]
async fn another_folder_s_draft_link_failures_and_skip_leave_the_pane_s_read_unmarked() {
    let (db, _tmp, root) = watched_root_over(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    let tables = bae_import_tables::ImportTables::new(db.clone());
    let shown = linked(&db, &root).await;
    save_verdict(&db, &shown, "shown-release").await;
    // A library release nothing of the pane names, for the other folder's
    // import to record.
    let elsewhere = ReleaseRecord::stored(
        &MetadataRef::new(Catalog::MusicBrainz, "mb-elsewhere").unwrap(),
        Some("mb-elsewhere-group".to_string()),
    );
    library_album(&db, "Elsewhere", "2026-01-01T00:00:00Z", elsewhere).await;
    let generation =
        tables.begin_folder_scan(&root, bae_import_base::VolumeKind::Local).await.unwrap();
    let mut live = import_list.follow_pane_head(Some(shown.key()));
    live.next_inline().await.expect("the query stays open").result.unwrap().expect("listed");

    let other = bae_import_base::CandidateKey::folder(&folder_below(&root, "Other"));
    let other = key_candidate(&root, &other);
    let hash = other.files.content_hash();
    assert_ne!(hash, shown.files.content_hash(), "the folders hold different files");
    tables.save_folder_scan_item(&root, generation, &ScanItem::Valid(other.clone())).await.unwrap();
    assert!(!live.is_marked_for_rerun(), "the pane reads none of another folder's scan");

    let record = LookupRef::new(LookupCatalog::MusicBrainz, "mb-linked");
    let draft = tables.load_import_candidate_pane_rows(&hash).await.unwrap().draft.release_edit();
    tables
        .replace_metadata(
            &hash,
            &other.key(),
            &draft,
            Some(&MetadataProvenance::ExternalRelease { record: record.clone() }),
            &[],
        )
        .await
        .unwrap();
    assert!(!live.is_marked_for_rerun(), "the pane reads none of another folder's draft");

    tables
        .replace_link(
            &hash,
            Some(&bae_import_base::ReleaseLink::Pressing(bae_identify::PressingLink {
                record,
                partners: vec![],
            })),
            &[],
        )
        .await
        .unwrap();
    assert!(!live.is_marked_for_rerun(), "the pane reads none of another folder's link");

    tables
        .save_import_candidate_failure(
            &hash,
            0,
            &ImportFailure {
                reason: bae_import_base::ImportFailureReason {
                    detail: "the import failed".to_string(),
                },
                failed_at: fixed_now(),
            },
        )
        .await
        .unwrap();
    assert!(!live.is_marked_for_rerun(), "the pane reads none of another folder's import failure");

    tables
        .save_import_pane_failure(
            &other.key(),
            Some(bae_import_base::PaneFailure {
                command: bae_import_base::PaneCommand::Import,
                error: bae_diagnostics::UiError::import("the command failed"),
            }),
        )
        .await
        .unwrap();
    assert!(!live.is_marked_for_rerun(), "the pane reads none of another folder's pane failure");

    tables.set_import_candidate_skipped(&other.key().test_folder(), true).await.unwrap();
    assert!(!live.is_marked_for_rerun(), "the pane reads none of another folder's skip");

    let imported = bae_util::test_ids::test_uuid("Elsewhere release");
    db.write(move |sql| {
        bae_import_tables::import_origin::record_on(&sql, &imported, &hash)?;
        Ok::<_, bae_store::DbError>(())
    })
    .await
    .unwrap();
    assert!(!live.is_marked_for_rerun(), "the pane reads none of another folder's import");
}
