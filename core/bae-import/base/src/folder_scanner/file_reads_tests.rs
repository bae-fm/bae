//! What a pass knows it has read of each file, and the reads it takes again
//! only where a file changed.

use super::*;
use crate::file_tag_snapshot::TagPictureRead;
use crate::folder_scanner::tests::*;
use bae_catalogs::remote_image::CoverImageType;
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_files::TestFolder;
use std::sync::Arc;

/// One valid release at `/music/Album` holding the track `01.flac`, measured
/// as `audio`.
fn stored_release(audio: ScannedAudio) -> ScanItem {
    let mut file =
        ScannedFile::new(PathBuf::from("/music/Album/01.flac"), "01.flac".to_string(), 10, 1);
    file.source_audio = Some(audio);
    ScanItem::Valid(FolderCandidate {
        path: PathBuf::from("/music/Album"),
        file_root: PathBuf::from("/music/Album"),
        name: "Album".to_string(),
        files: CategorizedFiles {
            files: vec![CandidateFile { file, role: FileRole::Audio }],
            parts: Vec::new(),
        },
        watched_folder_path: std::path::PathBuf::from("/music"),
        scope: ReleaseFileScope::Direct,
        file_edit_revision: 0,
        relative_folder: crate::RelativeFolder::test("Album"),
        grouping: None,
    })
}

fn measured(duration_ms: u64) -> ScannedAudio {
    let mut audio = ScannedFile::new(PathBuf::from("/x"), "x".to_string(), 1, 1)
        .with_test_flac_audio()
        .source_audio
        .unwrap();
    audio.duration_ms = duration_ms;
    audio
}

/// Stored rows that measure one version of a file two ways are a store no
/// scan wrote: the pass reading from them fails rather than take either.
#[test]
fn stored_rows_that_disagree_about_a_file_fail_the_pass() {
    let error = FileReads::stored(
        &[
            FolderEntry::Release(stored_release(measured(5_000))),
            FolderEntry::Release(stored_release(measured(6_000))),
        ],
        &[],
        Arc::new(crate::file_tag_reader::LoftyFileTagReader),
        coven::FileBudget::for_test(),
        crate::left_out::unreported_inputs(),
    )
    .err()
    .expect("the rows disagree");
    assert!(error.to_string().contains("/music/Album/01.flac"), "{error}");
    assert!(FileReads::stored(
        &[
            FolderEntry::Release(stored_release(measured(5_000))),
            FolderEntry::Release(stored_release(measured(5_000))),
        ],
        &[],
        Arc::new(crate::file_tag_reader::LoftyFileTagReader),
        coven::FileBudget::for_test(),
        crate::left_out::unreported_inputs()
    )
    .is_ok());
}

/// Reads tags as a scan does, says each track embeds the pictures `pictures`
/// names for its file name, and counts each read of each file.
struct PictureReader {
    pictures: HashMap<String, HeldPictures>,
    reads: std::sync::Mutex<HashMap<PathBuf, u64>>,
}

/// The pictures one file embeds, each with its bytes and type.
type HeldPictures = Vec<(Vec<u8>, CoverImageType)>;

impl PictureReader {
    fn new(pictures: Vec<(&str, HeldPictures)>) -> Arc<Self> {
        let pictures = pictures.into_iter().map(|(name, held)| (name.to_string(), held)).collect();
        Arc::new(Self { pictures, reads: Default::default() })
    }

    /// Every track embeds one front picture of `size` zero bytes.
    fn of_size(size: usize) -> Arc<Self> {
        Self::new(
            ["01.flac", "02.flac"]
                .into_iter()
                .map(|name| (name, vec![(vec![0; size], CoverImageType::Front)]))
                .collect(),
        )
    }

    fn reads_of(&self, path: &Path) -> u64 {
        self.reads.lock().unwrap().get(path).copied().unwrap_or(0)
    }
}

impl crate::file_tag_reader::FileTagReader for PictureReader {
    fn read(
        &self,
        path: &Path,
        file: &mut dyn crate::file_tag_reader::TagSource,
    ) -> Result<crate::file_tag_reader::FileTagRead, crate::file_tag_reader::TagReadFailure> {
        *self.reads.lock().unwrap().entry(path.to_path_buf()).or_default() += 1;
        let mut read = crate::file_tag_reader::LoftyFileTagReader.read(path, file)?;
        let name = path.file_name().and_then(|name| name.to_str()).unwrap_or_default();
        read.pictures = self
            .pictures
            .get(name)
            .into_iter()
            .flatten()
            .map(|(data, picture_type)| TagPictureRead::test_jpeg(data.clone(), *picture_type))
            .collect();
        Ok(read)
    }
}

/// The releases a scan of `root` through `reads` reads, as it last says them.
fn scan_reading(root: &Path, reads: &FileReads) -> Vec<FolderCandidate> {
    let mut releases = BTreeMap::new();
    let ids = coven::SequentialIds::new();
    let new_key = || new_grouping_key(&ids);
    scan_for_candidates_with_reader_cancellable_and_directories(
        &OsDirectoryReader,
        root.to_path_buf(),
        &ScanReadings {
            stored: &StoredCandidateEdits::none(),
            decisions: &FolderReleaseDecisions::default(),
            new_grouping_key: &new_key,
        },
        reads,
        &ScanCancellation::new(),
        |_| {},
        |item| {
            if let WalkItem::Entry(FolderEntry::Release(ScanItem::Valid(candidate))) = item {
                releases.insert(candidate.key(), candidate);
            }
        },
        |_| {},
    )
    .unwrap();
    releases.into_values().collect()
}

fn audio_of(release: &FolderCandidate) -> Vec<ScannedFile> {
    release.files.audio().cloned().collect()
}

/// Three tracks, the first two embedding one front picture and the third a
/// different back picture, give two distinct pictures, each track naming its
/// own by hash; the pass reads no track's tags again to say so.
#[test]
fn a_release_keeps_every_distinct_picture_its_tracks_embed() {
    let tmp = TestFolder::new();
    let album = tmp.path().join("Album");
    tmp.create_folder(&album);
    for name in ["01.flac", "02.flac", "03.flac"] {
        tmp.write(album.join(name), fake_flac());
    }
    let front = (vec![1; 16], CoverImageType::Front);
    let back = (vec![2; 16], CoverImageType::Back);
    let reader = PictureReader::new(vec![
        ("01.flac", vec![front.clone()]),
        ("02.flac", vec![front.clone()]),
        ("03.flac", vec![back.clone()]),
    ]);
    let reads = FileReads::new(
        reader.clone(),
        coven::FileBudget::for_test(),
        crate::left_out::unreported_inputs(),
    );
    let [release] = scan_reading(tmp.path(), &reads).try_into().unwrap();
    let audio = audio_of(&release);

    let reading = reads.tag_snapshot(&audio, None).unwrap();

    let front_hash = bae_util::fs::hash_bytes(&front.0);
    let back_hash = bae_util::fs::hash_bytes(&back.0);
    assert_eq!(
        reading.pictures.iter().map(|picture| picture.hash.as_str()).collect::<Vec<_>>(),
        [front_hash.as_str(), back_hash.as_str()]
    );
    let held = |fact: &FileTagFact| {
        fact.pictures
            .iter()
            .map(|picture| (picture.hash.clone(), picture.picture_type))
            .collect::<Vec<_>>()
    };
    assert_eq!(held(&reading.files[0]), [(front_hash.clone(), CoverImageType::Front)]);
    assert_eq!(held(&reading.files[1]), [(front_hash, CoverImageType::Front)]);
    assert_eq!(held(&reading.files[2]), [(back_hash, CoverImageType::Back)]);
    for file in &audio {
        assert_eq!(reader.reads_of(&file.version.path), 1, "{}", file.relative_path);
    }
}

/// A rescan takes an unchanged file's pictures from the stored reading, and
/// reads a changed file again.
#[test]
fn a_rescan_reads_only_the_changed_tracks_pictures_again() {
    let tmp = TestFolder::new();
    let album = tmp.path().join("Album");
    tmp.create_folder(&album);
    for name in ["01.flac", "02.flac", "03.flac"] {
        tmp.write(album.join(name), fake_flac());
    }
    let front = (vec![1; 16], CoverImageType::Front);
    let back = (vec![2; 16], CoverImageType::Back);
    let reader = PictureReader::new(vec![
        ("01.flac", vec![front.clone()]),
        ("02.flac", vec![front]),
        ("03.flac", vec![back]),
    ]);
    let first = FileReads::new(
        reader.clone(),
        coven::FileBudget::for_test(),
        crate::left_out::unreported_inputs(),
    );
    let [release] = scan_reading(tmp.path(), &first).try_into().unwrap();
    let mut audio = audio_of(&release);
    let reading = first.tag_snapshot(&audio, None).unwrap();
    let stored = reading.clone();

    let changed = album.join("03.flac");
    tmp.write(&changed, [fake_flac(), vec![0]].concat());
    let metadata = tmp.metadata(&changed);
    audio[2] = ScannedFile::new(
        changed.clone(),
        "03.flac".to_string(),
        metadata.len(),
        crate::folder_scanner::file_modified_at_ns(&changed, &metadata).unwrap(),
    );
    let rescan = FileReads::new(
        reader.clone(),
        coven::FileBudget::for_test(),
        crate::left_out::unreported_inputs(),
    );

    let again = rescan.tag_snapshot(&audio, Some(&stored)).unwrap();

    assert_eq!(reader.reads_of(&audio[0].version.path), 1);
    assert_eq!(reader.reads_of(&audio[1].version.path), 1);
    assert_eq!(reader.reads_of(&audio[2].version.path), 2);
    assert_eq!(again.files[0].pictures, stored.files[0].pictures);
    assert_eq!(again.files[2].pictures, stored.files[2].pictures);
    assert_eq!(again.pictures, stored.pictures);
}

/// A walk of a pass that stores as it reads, over two releases under one
/// folder of the root, which one walk reads in order. Each track embeds more
/// bytes of pictures than the pass keeps.
struct PicturedWalk {
    reader: Arc<PictureReader>,
    reads: Arc<FileReads>,
    cancellation: ScanCancellation,
    walk: tokio::task::JoinHandle<Result<(), FolderScanError>>,
    first: PathBuf,
    second: PathBuf,
    _tmp: TestFolder,
}

impl PicturedWalk {
    #[expect(
        clippy::disallowed_methods,
        reason = "test code: it takes the runtime the test runs on"
    )]
    fn start() -> Self {
        let tmp = TestFolder::new();
        for folder in ["Releases/First", "Releases/Second"] {
            tmp.create_folder(folder);
            tmp.write(tmp.path().join(folder).join("01.flac"), fake_flac());
        }
        let root = tmp.path().to_path_buf();
        let reader = PictureReader::of_size(5);
        let runtime = tokio::runtime::Handle::current();
        let reads = Arc::new(
            FileReads::new(
                reader.clone(),
                coven::FileBudget::for_test(),
                crate::left_out::unreported_inputs(),
            )
            .storing_as_it_reads(runtime.clone(), 4),
        );
        let cancellation = ScanCancellation::new();
        let walk = runtime.spawn_blocking({
            let (root, reads) = (root.clone(), reads.clone());
            let cancellation = cancellation.clone();
            move || {
                let ids = coven::SequentialIds::new();
                let new_key = || new_grouping_key(&ids);
                scan_for_candidates_with_reader_cancellable_and_directories(
                    &OsDirectoryReader,
                    root,
                    &ScanReadings {
                        stored: &StoredCandidateEdits::none(),
                        decisions: &FolderReleaseDecisions::default(),
                        new_grouping_key: &new_key,
                    },
                    &reads,
                    &cancellation,
                    |_| {},
                    |_| {},
                    |_| {},
                )
            }
        });
        Self {
            reader,
            reads,
            cancellation,
            walk,
            first: root.join("Releases/First/01.flac"),
            second: root.join("Releases/Second/01.flac"),
            _tmp: tmp,
        }
    }

    /// Wait until the walk waits for room.
    async fn waits_for_room(&self) {
        let mut waits = self.reads.waited.subscribe();
        tokio::time::timeout(HANG_GUARD, waits.wait_for(|waits| *waits > 0))
            .await
            .expect("the walk waits for room")
            .expect("these reads hold the sender");
    }

    async fn ended(self) -> (Result<(), FolderScanError>, Arc<PictureReader>) {
        let ended = tokio::time::timeout(HANG_GUARD, self.walk)
            .await
            .expect("the walk ends")
            .expect("the walk did not panic");
        (ended, self.reader)
    }
}

/// The items the walk has handed over when it waits: the first release,
/// tentative and then settled.
const ITEMS_AT_THE_WAIT: usize = 2;

/// Before it reads a further release's tracks, the walk waits while the pass
/// keeps too many pictures and an item is still to be stored. Once the pass
/// keeps no more pictures it reads on, and each track is opened once.
#[tokio::test(flavor = "multi_thread")]
async fn a_walk_waits_for_room_until_its_pictures_are_let_go() {
    let walk = PicturedWalk::start();
    walk.waits_for_room().await;
    assert_eq!(walk.reader.reads_of(&walk.first), 1);
    assert_eq!(walk.reader.reads_of(&walk.second), 0);

    let first = scanned(&walk._tmp, &walk.first).version;
    walk.reads.items_stored(0, [&first]);

    let (first, second) = (walk.first.clone(), walk.second.clone());
    let (ended, reader) = walk.ended().await;
    ended.expect("the walk reads the root");
    assert_eq!(reader.reads_of(&first), 1);
    assert_eq!(reader.reads_of(&second), 1);
}

/// Once every item handed over is stored the walk reads on, though the pass
/// keeps the pictures still.
#[tokio::test(flavor = "multi_thread")]
async fn a_walk_waits_for_room_until_its_items_are_stored() {
    let walk = PicturedWalk::start();
    walk.waits_for_room().await;

    walk.reads.items_stored(ITEMS_AT_THE_WAIT, []);

    let second = walk.second.clone();
    let (ended, reader) = walk.ended().await;
    ended.expect("the walk reads the root");
    assert_eq!(reader.reads_of(&second), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_walk_that_waits_for_room_ends_when_it_is_cancelled() {
    let walk = PicturedWalk::start();
    walk.waits_for_room().await;

    walk.cancellation.cancel();

    let second = walk.second.clone();
    let (ended, reader) = walk.ended().await;
    assert!(matches!(ended, Err(FolderScanError::Cancelled)), "{ended:?}");
    assert_eq!(reader.reads_of(&second), 0);
}

#[test]
fn same_size_same_mtime_corrupt_replacement_is_not_served_from_probe_cache() {
    let result = run_scenario(vec![file("Album/01.flac", FileKind::Flac)]);
    let path = result.root.join("Album/01.flac");
    let original_metadata = result.tmp.metadata(&path);
    result.tmp.write(&path, vec![0; original_metadata.len() as usize]);
    result
        .tmp
        .open_with(&path, std::fs::OpenOptions::new().write(true))
        .set_times(std::fs::FileTimes::new().set_modified(original_metadata.modified().unwrap()))
        .unwrap();

    let items = scan_items(result.root);
    assert!(items.iter().any(|item| matches!(
        item,
        ScanItem::Invalid(invalid)
            if invalid.reason() == InvalidReason::DamagedAudio { count: 1 }
    )));
    assert!(!items
        .iter()
        .any(|item| matches!(item, ScanItem::Valid(candidate) if candidate.name == "Album")));
}

/// A track whose bytes can't be read says nothing of its audio: the scan
/// fails with the read's error instead of reading the folder as damaged audio.
#[cfg(unix)]
#[test]
fn an_unreadable_track_fails_the_scan_instead_of_reading_as_damaged_audio() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = TestFolder::new();
    let album = tmp.path().join("Album");
    tmp.create_folder(&album);
    let track = album.join("01.flac");
    tmp.write(&track, fake_flac());
    tmp.set_permissions(&track, std::fs::Permissions::from_mode(0o000));

    let result = scan_for_candidates_with_decisions(
        tmp.path().to_path_buf(),
        &StoredCandidateEdits::none(),
        &FolderReleaseDecisions::default(),
        &coven::SequentialIds::new(),
        |_| {},
    );

    tmp.set_permissions(&track, std::fs::Permissions::from_mode(0o600));
    match result {
        Err(FolderScanError::Io { path, source }) => {
            assert_eq!(path, track);
            assert_eq!(source.kind(), std::io::ErrorKind::PermissionDenied);
        }
        other => panic!("expected the track's read error, got {other:?}"),
    }
}

/// Run `read` over a pass's reads on a thread of its own while a test holds
/// the only place of a budget of one: the read waits for the budget, and
/// finishes once the place goes back. Returns what it read.
async fn read_after_waiting_for_the_only_place<T: Send + 'static>(
    read: impl FnOnce(FileReads) -> T + Send + 'static,
) -> T {
    let budget = coven::FileBudget::new(std::num::NonZeroUsize::MIN);
    let watch = budget.watch();
    let reads = FileReads::new(
        Arc::new(crate::file_tag_reader::LoftyFileTagReader),
        budget.clone(),
        crate::left_out::unreported_inputs(),
    );
    let held = budget.lease(1).await.unwrap();
    let waited = watch.lease_waits_from_now(1);

    let diagnostics = bae_diagnostics::Diagnostics::noop();
    let reading = diagnostics.blocking("read a file", move || read(reads));
    tokio::pin!(reading);
    tokio::select! {
        _ = &mut reading => panic!("the read opened its file without a place"),
        () = waited => {}
    }
    drop(held);

    let read = reading.await.unwrap();
    assert_eq!(watch.holding(), 0);
    assert_eq!(watch.leased(), 0);
    read
}

/// One track of a scanned folder.
fn one_scanned_track() -> (TestFolder, ScannedFile) {
    let tmp = TestFolder::new();
    let album = tmp.path().join("Album");
    tmp.create_folder(&album);
    tmp.write(album.join("01.flac"), fake_flac());
    let reads = FileReads::new(
        Arc::new(crate::file_tag_reader::LoftyFileTagReader),
        coven::FileBudget::for_test(),
        crate::left_out::unreported_inputs(),
    );
    let [release] = scan_reading(tmp.path(), &reads).try_into().unwrap();
    let track = audio_of(&release).remove(0);
    (tmp, track)
}

/// `path` as a scan lists it.
fn scanned(tmp: &TestFolder, path: &Path) -> ScannedFile {
    let metadata = tmp.metadata(path);
    ScannedFile::new(
        path.to_path_buf(),
        path.file_name().unwrap().to_string_lossy().into_owned(),
        metadata.len(),
        file_modified_at_ns(path, &metadata).unwrap(),
    )
}

#[tokio::test(flavor = "multi_thread")]
async fn a_probe_waits_for_a_place() {
    let (_tmp, track) = one_scanned_track();

    let playability =
        read_after_waiting_for_the_only_place(move |reads| reads.stream(&track).unwrap()).await;

    assert!(matches!(playability, Playability::Measured(_)), "{playability:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_tag_read_waits_for_a_place() {
    let (_tmp, track) = one_scanned_track();

    let tags =
        read_after_waiting_for_the_only_place(move |reads| reads.tags(&track).unwrap()).await;

    assert!(tags.is_ok(), "{tags:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_image_check_waits_for_a_place() {
    let tmp = TestFolder::new();
    let cover = tmp.write("cover.png", b"\x89PNG\r\n\x1a\n and a few more bytes of a picture");
    let version = scanned(&tmp, &cover).version;

    let decodes =
        read_after_waiting_for_the_only_place(move |reads| reads.image_decodes(version).unwrap())
            .await;

    assert!(decodes);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_cue_sheet_read_waits_for_a_place() {
    let tmp = TestFolder::new();
    let sheet = tmp.path().join("Album.cue");
    tmp.write(
        &sheet,
        "FILE \"Album.flac\" WAVE\n  TRACK 01 AUDIO\n    TITLE \"One\"\n    INDEX 01 00:00:00\n",
    );
    let file = scanned(&tmp, &sheet);

    let parsed =
        read_after_waiting_for_the_only_place(move |reads| reads.sheet(&file).unwrap()).await;

    assert!(parsed.is_some(), "the sheet parses");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_folder_listing_waits_for_a_place() {
    let tmp = TestFolder::new();
    tmp.create_folder("Album");
    tmp.write("Album/01.flac", fake_flac());
    let root = tmp.path().to_path_buf();

    let releases =
        read_after_waiting_for_the_only_place(move |reads| scan_reading(&root, &reads)).await;

    assert_eq!(releases.len(), 1, "the scan reads the folder once it has a place");
}
