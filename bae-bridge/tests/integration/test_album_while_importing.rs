//! The album page's release while another release imports. An import reads
//! its files from a watched folder, which is often a network share that also
//! holds the library's other originals; while it reads, that volume answers
//! late. What the database holds for an album never waits on the volume: the
//! album shows at once, and whether this device still holds its originals
//! follows when the volume answers.

use bae_import::{CandidateKey, ImportEvent, ImportServiceHandle};
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_files::TestFolder;

/// A one-track folder named `name` under the watched root, read by the import
/// service, its draft read from its own tags with `Artist Name` as its album
/// artist: ready to import. Each folder's track has a name of its own, so no
/// two folders are the same files.
async fn importable_folder(
    import: &ImportServiceHandle,
    temp: &TestFolder,
    root: &std::path::Path,
    name: &str,
) -> CandidateKey {
    let flac = bae_util::test_files::read_fixture(
        bae_import::test_fixtures::flac_dir().join("01 Test Track 1.flac"),
    );
    let folder = root.join(name);
    temp.write(folder.join(format!("01 {name}.flac")), &flac);
    import.add_watched_folder(root.to_path_buf()).await.unwrap();
    import.refresh_watched_folder(root.to_path_buf()).await.unwrap();
    let key = CandidateKey::folder(&folder);
    import.select_candidate_file_tags(key.clone()).await.unwrap();
    import
        .set_candidate_album_people(
            &key,
            vec![bae_import::Credited::plain(bae_import::PersonAssignment::named("Artist Name"))],
        )
        .await
        .unwrap();
    key
}

/// What the import `import_id` reported: the release it created, or the error
/// it failed with. Every other event on the stream is skipped.
async fn import_outcome(
    events: &mut bae_import::ImportEvents,
    import_id: &str,
) -> Result<(String, String), String> {
    loop {
        let event = tokio::time::timeout(HANG_GUARD, events.recv())
            .await
            .expect("the import reports its result")
            .expect("the import event stream remains open");
        let ImportEvent::ImportProgress { progress, .. } = event else {
            continue;
        };
        match progress {
            bae_import::ImportProgress::Complete { import_id: completed, id, album_id }
                if completed == import_id =>
            {
                return Ok((id, album_id))
            }
            bae_import::ImportProgress::Failed { import_id: failed, error }
                if failed == import_id =>
            {
                return Err(error)
            }
            _ => {}
        }
    }
}

/// The import's measuring thread, held by
/// [`ImportServiceHandle::hold_progress_at`] and let go on drop, so a test
/// that fails first does not leave the import worker waiting while the
/// services it runs in are torn down.
struct HeldImport<'a>(&'a ImportServiceHandle);

impl Drop for HeldImport<'_> {
    fn drop(&mut self) {
        self.0.release_progress();
    }
}

/// The import is held partway through measuring its tracks. The shown
/// album's release arrives anyway, and says the release plays here from the
/// originals the library records, without asking the disk.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_album_opened_while_another_release_imports_shows_at_once() {
    let tmp = TestFolder::new();
    let library = bae_app_base::test_libraries::open_test_library(&tmp.path().join("db")).await;
    let import = library.start_import().await.unwrap();
    let root = tmp.path().join("Collection");
    let shown_key = importable_folder(&import, &tmp, &root, "Shown Album").await;
    let importing_key = importable_folder(&import, &tmp, &root, "Importing Album").await;
    let mut events = import.every_event();
    let importing_id = import.start_import(&shown_key).await.unwrap().expect_queued();
    let (shown_release, shown_album) =
        import_outcome(&mut events, &importing_id).await.expect("the shown album imports");

    import.hold_progress_at(bae_import::ImportPhase::MeasuringLoudness);
    let held = HeldImport(&import);
    let importing = import.start_import(&importing_key).await.unwrap().expect_queued();
    tokio::time::timeout(HANG_GUARD, import.progress_held())
        .await
        .expect("the import reaches its measurement");

    let mut values = bae_bridge::reads::album_release::subscribe_album_release(library.store());
    values
        .requests()
        .set(Some(bae_views::album_detail::AlbumDetailRequest::album(shown_album)))
        .unwrap();
    let shown = tokio::time::timeout(HANG_GUARD, values.next_inline())
        .await
        .expect("the release arrives while the other import runs")
        .expect("the release's read stays open")
        .result
        .expect("the release reads")
        .expect("the release is present");
    assert_eq!(shown.id, shown_release);
    assert!(
        shown.offers_playback,
        "the library records this device holding the originals, so the release plays here"
    );
    drop(held);
    import_outcome(&mut events, &importing).await.expect("the held import finishes");

    drop(values);
    bae_util::test_spawn::on_blocking_pool(move || import.stop_and_join()).await;
}
