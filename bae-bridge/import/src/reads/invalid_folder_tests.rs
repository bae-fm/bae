//! The head, images and files of a folder that failed validation, as the pane
//! looking into it reads them.

use super::{subscribe_invalid_files, subscribe_invalid_head, subscribe_invalid_images};
use crate::types::{
    BridgeCandidateImages, BridgeInvalidCandidate, BridgeInvalidCandidateFiles, BridgeInvalidReason,
};
use bae_bridge_shared::{BridgeAudioDamage, BridgeMappingRole};
use bae_import::folder_scanner::{
    AudioDamage, CategorizedFiles, FileVersion, InvalidCandidate, ProposedRole, ScanItem,
    SkippedFile,
};
use bae_import::tables::ImportTables;
use bae_import::{CandidateKey, FolderCandidate, RelativeFolder, ReleaseFileScope};
use bae_playback::tables::PlaybackNowRow;
use bae_playback::{PlaybackChange, PreviewState};
use bae_store::test_fixtures::kept_store::KeptSeeds;
use bae_track_audio::PreviewTarget;
use bae_util::test_channels::HANG_GUARD;
use std::path::{Path, PathBuf};

/// The watched folder the tests' library scanned. The scan stores rows and no
/// test reads the disk, so no folder is at this path.
const WATCHED: &str = "/watched";

/// The library every test here reads: [`WATCHED`], in which a scan stored a
/// folder that failed validation holding a playable file, a damaged one, a cue
/// sheet and two images, and a folder that passed. Raise `version` when the
/// scan stores different rows.
static SCANNED: KeptSeeds = KeptSeeds {
    schema: bae_app_base::SCHEMA,
    version: 1,
    sizes: &[1],
    seed: |store, _, _, _| Box::pin(scan(store.clone())),
    seed_name: concat!(module_path!(), "::SCANNED"),
};

/// The folder of [`WATCHED`] that failed validation.
fn broken_folder() -> PathBuf {
    Path::new(WATCHED).join("Half Copied")
}

/// The folder of [`WATCHED`] that passed validation.
fn passed_folder() -> PathBuf {
    Path::new(WATCHED).join("Passed")
}

/// Store in `store` what a scan of [`WATCHED`] finds.
async fn scan(store: bae_store::Store) {
    let tables = ImportTables::new(store);
    let root = PathBuf::from(WATCHED);
    let folder = broken_folder();
    let file = |name: &str, size, role| SkippedFile {
        relative_path: name.to_string(),
        file: FileVersion { path: folder.join(name), size, modified_at_ns: 1 },
        role,
    };
    let invalid = InvalidCandidate {
        path: folder.clone(),
        name: "Half Copied".to_string(),
        watched_folder_path: root.clone(),
        relative_folder: RelativeFolder::test("Half Copied"),
        grouping: None,
        files: vec![
            file("01.flac", 1_000, ProposedRole::Audio),
            file("02.flac", 4_096, ProposedRole::DamagedAudio { damage: AudioDamage::Unreadable }),
            file("Album.cue", 200, ProposedRole::Cue),
            file("Scans/back.jpg", 8, ProposedRole::Image),
            file("front.jpg", 4, ProposedRole::Image),
        ],
        tags: None,
    };
    let passed = FolderCandidate {
        path: passed_folder(),
        file_root: passed_folder(),
        name: "Passed".to_string(),
        files: CategorizedFiles { files: Vec::new(), parts: Vec::new() },
        watched_folder_path: root.clone(),
        scope: ReleaseFileScope::Recursive,
        file_edit_revision: 0,
        relative_folder: RelativeFolder::test("Passed"),
        grouping: None,
    };
    tables.add_watched_import_folder(&root).await.unwrap();
    let generation = tables.begin_folder_scan(&root, bae_import::VolumeKind::Local).await.unwrap();
    for item in [ScanItem::Invalid(invalid), ScanItem::Valid(passed)] {
        tables.save_folder_scan_item(&root, generation, &item).await.unwrap();
    }
    tables.finish_folder_scan(&root, generation, None).await.unwrap();
}

/// A test's own copy of [`SCANNED`].
struct Scanned {
    store: bae_store::Store,
    folder: PathBuf,
    invalid: CandidateKey,
    valid: CandidateKey,
    _temp: bae_util::test_files::TestFolder,
}

async fn scanned() -> Scanned {
    let (store, copy) = SCANNED.seeded_copy(1).await;
    Scanned {
        store,
        folder: broken_folder(),
        invalid: CandidateKey::folder(&broken_folder()),
        valid: CandidateKey::folder(&passed_folder()),
        _temp: copy,
    }
}

/// The first value the read gives once it is set to `key`.
async fn read_at<Value>(
    mut live: coven::ReconfigurableLiveQuery<Option<CandidateKey>, Value, bae_store::DbError>,
    key: &CandidateKey,
) -> Value
where
    Value: Clone + PartialEq + Send + 'static,
{
    let asked = Some(key.clone());
    live.requests().set(asked.clone()).unwrap();
    tokio::time::timeout(HANG_GUARD, async {
        loop {
            let event = live.next_inline().await.expect("the query stays open");
            if event.request == asked {
                break event.result.unwrap();
            }
        }
    })
    .await
    .expect("the request delivers")
}

async fn head(scanned: &Scanned, key: &CandidateKey) -> Option<BridgeInvalidCandidate> {
    read_at(subscribe_invalid_head(&scanned.store), key).await
}

async fn images(scanned: &Scanned, key: &CandidateKey) -> Option<BridgeCandidateImages> {
    read_at(subscribe_invalid_images(&scanned.store), key).await
}

async fn files(scanned: &Scanned, key: &CandidateKey) -> Option<BridgeInvalidCandidateFiles> {
    read_at(subscribe_invalid_files(&scanned.store), key).await
}

/// Each file's id, with whether the preview player holds it where it can play.
fn previewing(files: &BridgeInvalidCandidateFiles) -> Vec<(&str, Option<bool>)> {
    files
        .files
        .iter()
        .map(|file| {
            (file.file_id.as_str(), file.audition.as_ref().map(|audition| audition.previewing))
        })
        .collect()
}

/// The head names the folder at the key the read is set to and says why it
/// failed.
#[tokio::test]
async fn the_broken_folder_s_head_says_why_the_folder_failed() {
    let scanned = scanned().await;
    let head = head(&scanned, &scanned.invalid).await.expect("the key names a broken folder");
    assert_eq!(head.candidate_key, Vec::<u8>::from(scanned.invalid.clone()));
    assert_eq!(head.source_folder_name, "Half Copied");
    assert_eq!(head.reason, BridgeInvalidReason::DamagedAudio { count: 1 });
}

/// The images are read in the folder's order, each named by its file's own
/// name.
#[tokio::test]
async fn the_broken_folder_s_images_are_read_as_its_scan_stored_them() {
    let scanned = scanned().await;
    let images = images(&scanned, &scanned.invalid).await.expect("the folder holds images");
    assert_eq!(
        images
            .images
            .iter()
            .map(|image| (image.file_id.as_str(), image.name.as_str(), image.file.size))
            .collect::<Vec<_>>(),
        [("Scans/back.jpg", "back.jpg", 8), ("front.jpg", "front.jpg", 4)]
    );
}

/// Every other file is read with what it is, and only playable audio can be
/// previewed.
#[tokio::test]
async fn the_broken_folder_s_other_files_are_read_with_what_each_is() {
    let scanned = scanned().await;
    let files = files(&scanned, &scanned.invalid).await.expect("the folder holds other files");
    assert_eq!(
        files.files.iter().map(|file| file.role).collect::<Vec<_>>(),
        [
            BridgeMappingRole::Audio,
            BridgeMappingRole::DamagedAudio { damage: BridgeAudioDamage::Unreadable },
            BridgeMappingRole::Document,
        ]
    );
    assert_eq!(
        previewing(&files),
        [("01.flac", Some(false)), ("02.flac", None), ("Album.cue", None)]
    );
}

/// The reads show nothing for a folder that passed validation.
#[tokio::test]
async fn a_folder_that_passed_reads_as_no_broken_folder() {
    let scanned = scanned().await;
    assert!(head(&scanned, &scanned.valid).await.is_none());
    assert!(images(&scanned, &scanned.valid).await.is_none());
    assert!(files(&scanned, &scanned.valid).await.is_none());
}

/// A preview of one of the folder's audio files reruns the files read, which
/// marks that file, and leaves the images read alone.
#[tokio::test]
async fn a_preview_marks_only_the_broken_folder_s_files_read() {
    let scanned = scanned().await;
    let asked = Some(scanned.invalid.clone());
    let mut images = subscribe_invalid_images(&scanned.store);
    let mut files = subscribe_invalid_files(&scanned.store);
    images.requests().set(asked.clone()).unwrap();
    files.requests().set(asked.clone()).unwrap();
    while images.next_inline().await.expect("the query stays open").request != asked {}
    while files.next_inline().await.expect("the query stays open").request != asked {}

    let playing = PreviewState::Playing {
        target: PreviewTarget::whole_file(scanned.folder.join("01.flac")),
        duration_ms: 1_000,
    };
    PlaybackNowRow::new(scanned.store.clone())
        .apply(&PlaybackChange::Preview(playing))
        .await
        .unwrap();

    assert!(files.is_marked_for_rerun(), "the files read marks the file the preview plays");
    assert!(!images.is_marked_for_rerun(), "a preview leaves the images alone");
    let marked = tokio::time::timeout(HANG_GUARD, files.next_inline())
        .await
        .expect("the preview reaches the files read")
        .expect("the query stays open")
        .result
        .unwrap()
        .expect("the folder holds other files");
    assert_eq!(previewing(&marked)[0], ("01.flac", Some(true)));
}
