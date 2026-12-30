//! Which of the import screen's live queries a scan's writes rerun. The reads
//! of the pane's head, of its draft's summary, of its track table and of a
//! candidate's cover picker read only their candidate's rows, so a scan writing
//! other folders must not rerun them. Each folder holds one file of a size no
//! other folder's file has, so each write stores rows of its own, as a real
//! scan's folders do.

use bae_bridge_import::ImportServices;
use bae_import::folder_scanner::{
    CandidateFile, CategorizedFiles, FileRole, ScanItem, ScannedAudio, ScannedFile,
};
use bae_import::RelativeFolder;
use bae_import::{CandidateKey, FolderCandidate, ReleaseFileScope};
use std::path::Path;

/// The folder `name` below `root`, holding one FLAC of `size` bytes.
fn folder(root: &Path, name: &str, size: u64) -> ScanItem {
    folder_with(root, name, size, &[])
}

/// The folder `name` below `root`, holding one FLAC of `size` bytes and the
/// images `images`, by their names.
fn folder_with(root: &Path, name: &str, size: u64, images: &[&str]) -> ScanItem {
    let path = root.join(name);
    let mut file = ScannedFile::new(path.join("01.flac"), "01.flac".to_string(), size, 1);
    file.source_audio = Some(ScannedAudio {
        content_type: bae_util::content_type::ContentType::Flac,
        container: bae_util::audio_container::AudioContainer::Flac,
        duration_ms: 5_000,
        format: bae_types::audio_format::AudioFormat {
            codec: "FLAC".to_string(),
            sample_rate_hz: 44_100,
            bits_per_sample: Some(16),
            bitrate_kbps: None,
            channels: 2,
        },
    });
    let images = images.iter().map(|image| CandidateFile {
        file: ScannedFile::new(path.join(image), image.to_string(), 500, 1),
        role: FileRole::Artwork,
    });
    ScanItem::Valid(FolderCandidate {
        file_root: path.clone(),
        path: path.clone(),
        name: name.to_string(),
        files: CategorizedFiles {
            files: std::iter::once(CandidateFile { file, role: FileRole::Audio })
                .chain(images)
                .collect(),
            parts: Vec::new(),
        },
        watched_folder_path: root.to_path_buf(),
        scope: ReleaseFileScope::Recursive,
        file_edit_revision: 0,
        relative_folder: RelativeFolder::of(Path::new(name)).unwrap(),
        grouping: None,
    })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_scan_leaves_the_open_candidate_pane_alone() {
    let temp = bae_util::test_files::TestFolder::new();
    let library = temp.create_folder("library");
    let test_library = bae_app_base::test_libraries::open_test_library(&library).await;
    let tables = bae_import::tables::ImportTables::new(test_library.store().clone());
    test_library.preferences().set_identify_automatically(false).await.unwrap();
    let services =
        crate::start_services(&test_library).await.expect("the test library's services start");

    let root = temp.path().join("watched");
    tables.add_watched_import_folder(&root).await.unwrap();
    let generation = tables.begin_folder_scan(&root, bae_import::VolumeKind::Local).await.unwrap();
    let seed = folder(&root, "0000 seed", 1_000);
    let ScanItem::Valid(seed_candidate) = &seed else { unreachable!("the folder is valid") };
    let key = CandidateKey::folder(&seed_candidate.path);
    tables.save_folder_scan_item(&root, generation, &seed).await.unwrap();

    // The pane's queries on the seed, as the pane reads them.
    let mut pane =
        ImportServices::subscribe_import_candidate_head_query_for_test(test_library.store());
    pane.requests().set(Some(key.clone())).unwrap();
    let mut summary =
        ImportServices::subscribe_import_candidate_summary_query_for_test(test_library.store());
    summary.requests().set(Some(key.clone())).unwrap();
    let mut tracks =
        ImportServices::subscribe_import_candidate_tracks_query_for_test(test_library.store());
    tracks.requests().set(Some(key.clone())).unwrap();
    pane.next_inline().await.expect("the head runs").result.unwrap().expect("the head reads");
    summary.next_inline().await.expect("the draft runs").result.unwrap().expect("the draft reads");
    tracks
        .next_inline()
        .await
        .expect("the track table runs")
        .result
        .unwrap()
        .expect("the track table reads");

    // Coven marks a query for a commit only when the commit changes a row the
    // query's conditions allow, so one scan write of another folder shows
    // whether a read is kept to the seed's rows.
    tables
        .save_folder_scan_item(&root, generation, &folder(&root, "0001 folder", 2_000))
        .await
        .unwrap();
    assert!(!pane.is_marked_for_rerun(), "the scan's write of another folder marks the pane");
    assert!(!summary.is_marked_for_rerun(), "the scan's write of another folder marks the summary");
    assert!(!tracks.is_marked_for_rerun(), "the scan's write of another folder marks the tracks");

    // A write of the seed's row marks the pane, so the pane was watching.
    tables.set_import_candidate_skipped(&seed_candidate.path, true).await.unwrap();
    assert!(pane.is_marked_for_rerun(), "the seed's standing is what the pane reads");
    services.library.close().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_scan_leaves_the_open_cover_gallery_alone() {
    let temp = bae_util::test_files::TestFolder::new();
    let library = temp.create_folder("library");
    let test_library = bae_app_base::test_libraries::open_test_library(&library).await;
    let tables = bae_import::tables::ImportTables::new(test_library.store().clone());
    test_library.preferences().set_identify_automatically(false).await.unwrap();
    let services =
        crate::start_services(&test_library).await.expect("the test library's services start");

    let root = temp.path().join("watched");
    tables.add_watched_import_folder(&root).await.unwrap();
    let generation = tables.begin_folder_scan(&root, bae_import::VolumeKind::Local).await.unwrap();
    let seed = folder(&root, "0000 seed", 1_000);
    let ScanItem::Valid(seed_candidate) = &seed else { unreachable!("the folder is valid") };
    let key = CandidateKey::folder(&seed_candidate.path);
    tables.save_folder_scan_item(&root, generation, &seed).await.unwrap();

    // The picker's query on the seed, as the picker reads it.
    let mut gallery = services.subscribe_cover_gallery_query_for_test();
    gallery
        .requests()
        .set(Some(bae_bridge_import::BridgeCoverGalleryRequest {
            candidate_key: key.into(),
            focus: None,
        }))
        .unwrap();
    gallery
        .next_inline()
        .await
        .expect("the picker runs")
        .result
        .unwrap()
        .expect("the picker reads");

    tables
        .save_folder_scan_item(&root, generation, &folder(&root, "0001 folder", 2_000))
        .await
        .unwrap();
    assert!(!gallery.is_marked_for_rerun(), "the scan's write of another folder marks the picker");

    // The scan finding an image in the seed's folder marks the picker, so the
    // picker was watching.
    tables
        .save_folder_scan_item(
            &root,
            generation,
            &folder_with(&root, "0000 seed", 1_000, &["cover.jpg"]),
        )
        .await
        .unwrap();
    assert!(gallery.is_marked_for_rerun(), "the seed's images are what the picker reads");
    services.library.close().await.unwrap();
}

/// The pane's head and the parts of its draft are reads of their own: a write
/// marks only the read whose rows it changes. Another folder's standing marks
/// none, a change of the shown candidate's standing marks the head and not the
/// draft, an edit of its draft marks the summary, and starting the preview
/// player marks only the track table. (A title edit marks the head too: the
/// list's row, which the head reads, shows the title.)
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_write_marks_only_the_pane_read_whose_rows_it_changes() {
    let temp = bae_util::test_files::TestFolder::new();
    let library = temp.create_folder("library");
    let test_library = bae_app_base::test_libraries::open_test_library(&library).await;
    let tables = bae_import::tables::ImportTables::new(test_library.store().clone());
    test_library.preferences().set_identify_automatically(false).await.unwrap();
    let services =
        crate::start_services(&test_library).await.expect("the test library's services start");

    let root = temp.path().join("watched");
    tables.add_watched_import_folder(&root).await.unwrap();
    let generation = tables.begin_folder_scan(&root, bae_import::VolumeKind::Local).await.unwrap();
    let mut keys = Vec::new();
    for (name, size) in [("shown", 1_000), ("other", 2_000)] {
        let item = folder(&root, name, size);
        let ScanItem::Valid(candidate) = &item else { unreachable!("the folder is valid") };
        keys.push(CandidateKey::folder(&candidate.path));
        tables.save_folder_scan_item(&root, generation, &item).await.unwrap();
    }
    tables.finish_folder_scan(&root, generation, None).await.unwrap();
    let [shown, other] = &keys[..] else { unreachable!("two folders") };

    let mut playback =
        bae_playback::tables::PlaybackNowRow::new(test_library.store().clone()).await.unwrap();
    let mut head =
        ImportServices::subscribe_import_candidate_head_query_for_test(test_library.store());
    head.requests().set(Some(shown.clone())).unwrap();
    let mut draft =
        ImportServices::subscribe_import_candidate_summary_query_for_test(test_library.store());
    draft.requests().set(Some(shown.clone())).unwrap();
    let mut tracks =
        ImportServices::subscribe_import_candidate_tracks_query_for_test(test_library.store());
    tracks.requests().set(Some(shown.clone())).unwrap();
    head.next_inline().await.expect("the head runs").result.unwrap().expect("the head reads");
    draft.next_inline().await.expect("the draft runs").result.unwrap().expect("the draft reads");
    tracks.next_inline().await.expect("the track table runs").result.unwrap();

    tables.set_import_candidate_skipped(&other.test_folder(), true).await.unwrap();
    assert!(
        !head.is_marked_for_rerun(),
        "another folder's standing changes nothing the head reads"
    );
    assert!(
        !draft.is_marked_for_rerun(),
        "another folder's standing changes nothing the draft reads"
    );

    tables.set_import_candidate_skipped(&shown.test_folder(), true).await.unwrap();
    assert!(head.is_marked_for_rerun(), "the shown candidate's standing is what the head reads");
    assert!(!draft.is_marked_for_rerun(), "a standing change leaves the draft alone");
    head.next_inline().await.expect("the head runs").result.unwrap().expect("the head reads");

    // Starting the preview player changes only what the track table marks.
    let playing = bae_playback::PreviewState::Playing {
        target: bae_track_audio::PreviewTarget::whole_file(shown.test_folder().join("01.flac")),
        duration_ms: 1_000,
    };
    playback.apply(&bae_playback::PlaybackChange::Preview(playing)).await.unwrap();
    assert!(tracks.is_marked_for_rerun(), "the track table marks the row the preview plays");
    assert!(!draft.is_marked_for_rerun(), "a preview leaves the summary alone");
    assert!(!head.is_marked_for_rerun(), "a preview leaves the head alone");

    // An edit of the draft marks the summary.
    services
        .library
        .import()
        .set_candidate_edit_field(
            shown,
            bae_import::DraftFieldEdit::Text {
                field: bae_import::CandidateEditField::AlbumTitle,
                value: "Retitled".to_string(),
            },
        )
        .await
        .unwrap();
    assert!(draft.is_marked_for_rerun(), "an edit of the draft is what the draft reads");
    services.library.close().await.unwrap();
}
