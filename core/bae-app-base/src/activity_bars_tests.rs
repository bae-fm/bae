use super::*;
use crate::test_libraries::setup_test_library;
use bae_transfers::{DownloadTransferProgress, MoveToThisDeviceTransferProgress, ReleaseTransfers};
use bae_views::{BatchBar, MovingShare};

fn file(n: u128) -> coven::FileId {
    coven::FileId(uuid::Uuid::from_u128(n))
}

/// Rows of a download line with `done` of its batch done and `moving`
/// downloading, each release with its share of the batch.
fn download_rows(done: f64, moving: &[(&str, f64)]) -> BatchBar<String> {
    BatchBar {
        done,
        moving: moving
            .iter()
            .map(|(release_id, share)| MovingShare { key: release_id.to_string(), share: *share })
            .collect(),
    }
}

/// The bar of the line of `kind` for `rows` and the releases `downloading`.
fn download_bar_of(
    kind: DownloadKind,
    rows: &BatchBar<String>,
    downloading: &BTreeMap<String, DownloadTransfer>,
) -> f64 {
    download_bar(rows, &kind_fractions(kind, downloading))
}

/// A move to this device that has downloaded none of its 40 bytes.
const MOVING: MoveToThisDeviceTransferProgress =
    MoveToThisDeviceTransferProgress { file: None, bytes_done: 0, bytes_total: 40, fraction: 0.0 };

/// `release`'s pin has downloaded `bytes_done` of its `bytes_total`.
fn pinning(release: &str, bytes_done: u64, bytes_total: u64) -> (String, DownloadTransfer) {
    (
        release.to_string(),
        DownloadTransfer::Pin(DownloadTransferProgress::new(bytes_done, bytes_total)),
    )
}

/// A pin batch's bar is the share its rows count done plus, for the release
/// downloading, its share of the batch times how far its pin has got: a
/// quarter done and a release of half the batch half downloaded is half.
#[test]
fn a_pin_bar_adds_the_downloading_release_to_the_share_done() {
    let rows = download_rows(0.25, &[("second", 0.5)]);
    let downloading = BTreeMap::from([pinning("second", 20, 40)]);

    assert_eq!(download_bar_of(DownloadKind::Pin, &rows, &downloading), 0.5);
}

/// A release the rows list as downloading, whose transfer has told nothing
/// yet, has downloaded none of its share; a transfer of the other kind
/// counts on the other line only.
#[test]
fn a_release_with_no_transfer_of_its_kind_adds_nothing() {
    let rows = download_rows(0.25, &[("second", 0.5)]);
    assert_eq!(download_bar_of(DownloadKind::Pin, &rows, &BTreeMap::new()), 0.25);

    let moving =
        BTreeMap::from([("second".to_string(), DownloadTransfer::MoveToThisDevice(MOVING))]);
    assert_eq!(download_bar_of(DownloadKind::Pin, &rows, &moving), 0.25);
}

/// A transfer whose release the rows no longer list as downloading adds
/// nothing: the rows count a stored release in their share done.
#[test]
fn a_transfer_the_rows_do_not_list_adds_nothing() {
    let rows = download_rows(1.0, &[]);
    let downloading = BTreeMap::from([pinning("second", 40, 40)]);

    assert_eq!(download_bar_of(DownloadKind::Pin, &rows, &downloading), 1.0);
}

/// The Uploading line's bar adds, for each file bae is sending, the file's
/// share of the batch times how much of its object coven has sent.
#[test]
fn an_upload_bar_adds_each_file_being_sent() {
    let (a, b) = (file(1), file(2));
    let rows = BatchBar {
        done: 0.5,
        moving: vec![MovingShare { key: a, share: 0.25 }, MovingShare { key: b, share: 0.25 }],
    };
    let sent =
        BTreeMap::from([(a, coven::TransferProgress { bytes_transferred: 50, bytes_total: 100 })]);

    assert_eq!(upload_bar(&rows, &sent), 0.5 + 0.25 * 0.5);
}

/// A move's progress changes a pin line's fractions not at all, so the pin
/// line's watch tells nothing for it.
#[test]
fn the_fractions_of_one_kind_leave_out_the_other_kind() {
    let downloading = BTreeMap::from([
        pinning("first", 20, 40),
        ("second".to_string(), DownloadTransfer::MoveToThisDevice(MOVING)),
    ]);

    let pins = kind_fractions(DownloadKind::Pin, &downloading);
    assert_eq!(pins.keys().collect::<Vec<_>>(), ["first"]);
    let moves = kind_fractions(DownloadKind::Move, &downloading);
    assert_eq!(moves.keys().collect::<Vec<_>>(), ["second"]);
}

/// The Syncing changes line's bar while bae sends a picture: a quarter of its
/// batch stored and half the batch being sent, half of that sent.
fn pictures(moving: &[(coven::FileId, f64)]) -> BatchBar<coven::FileId> {
    BatchBar {
        done: 0.25,
        moving: moving
            .iter()
            .map(|(key, share)| MovingShare { key: *key, share: *share })
            .collect(),
    }
}

fn progress(bytes_transferred: u64, bytes_total: u64) -> coven::TransferProgress {
    coven::TransferProgress { bytes_transferred, bytes_total }
}

/// The Syncing changes line's bar counts the pictures while one is being sent,
/// whatever the pass says; else the bytes of the changes the pass sends, or
/// the slots a long pass read and applied; else nothing.
#[test]
fn a_syncing_bar_shows_the_first_count_sync_has() {
    let sent = BTreeMap::from([(file(1), progress(1, 2))]);
    let sending = Some(coven::PassProgress::Sending(progress(30, 40)));
    let reading = Some(coven::PassProgress::Reading { read: 100, applied: 25, total: 100 });
    let being_sent = pictures(&[(file(1), 0.5)]);
    let none = pictures(&[]);

    assert_eq!(syncing_bar(&being_sent, &sent, sending), Some(0.25 + 0.5 * 0.5));
    assert_eq!(syncing_bar(&none, &sent, sending), Some(0.75));
    assert_eq!(syncing_bar(&none, &sent, reading), Some(125.0 / 200.0));
    assert_eq!(syncing_bar(&none, &sent, None), None);
}

/// A failed read of the picture batch is told as the line's failure, with no
/// bar.
#[tokio::test]
async fn a_failed_read_of_the_syncing_bar_is_told() {
    let (library, _dir) = setup_test_library().await;
    let store = library.store();
    let pictures = bae_views::subscribe_picture_bar(store)
        .process(|_| Err(DbError::unreadable("the picture batch", "the test's failure")));
    let mut bar = SyncingBarWatch::of(
        store.results(pictures),
        store.subscribe_upload_transfers(),
        store.subscribe_pass_progress(),
    );
    let told = tokio::time::timeout(bae_util::test_channels::HANG_GUARD, bar.next_counted())
        .await
        .expect("the line tells its failure")
        .expect("the store stays open")
        .value;
    assert!(matches!(told, Err(DbError::Unreadable { .. })), "{told:?}");
}

/// The watch's next change: its line, and its bar unless the line's read
/// failed.
async fn next_change(bars: &mut ActivityBarsWatch) -> (ActivityLine, Result<Option<f64>, ()>) {
    let change = tokio::time::timeout(bae_util::test_channels::HANG_GUARD, bars.next_counted())
        .await
        .expect("a line tells its bar")
        .value;
    (change.line, change.bar.map_err(drop))
}

/// A line that ended leaves the other lines' bars running, and once the
/// four have ended the watch waits.
#[tokio::test]
async fn a_line_that_ended_leaves_the_other_lines_running() {
    let (library, _dir) = setup_test_library().await;
    let store = library.store();
    // A bug ends the uploads' query on its first run.
    let uploads = bae_views::subscribe_upload_bar(store)
        .process(|_| Err(DbError::bug("read the upload bar", "the test ends the query")));
    let pins = ReleaseTransfers::new();
    let moves = ReleaseTransfers::new();
    let download = |kind, transfers: &ReleaseTransfers<DownloadTransfer>| {
        let rows = store.results(bae_views::subscribe_download_bar(store, kind));
        DownloadBarWatch::of(kind, rows, transfers.watch())
    };
    let mut bars =
        ActivityBarsWatch::of(
            UploadBarWatch::of(store.results(uploads), store.subscribe_upload_transfers()),
            download(DownloadKind::Pin, &pins),
            download(DownloadKind::Move, &moves),
            // A bug ends the syncing line's query on its first run too.
            SyncingBarWatch::of(
                store.results(bae_views::subscribe_picture_bar(store).process(|_| {
                    Err(DbError::bug("read the picture bar", "the test ends the query"))
                })),
                store.subscribe_upload_transfers(),
                store.subscribe_pass_progress(),
            ),
        );
    let mut first = Vec::new();
    while first.len() < 4 {
        first.push(next_change(&mut bars).await);
    }
    for told in [
        (ActivityLine::Uploads, Err(())),
        (ActivityLine::Pins, Ok(Some(0.0))),
        (ActivityLine::MovingToThisDevice, Ok(Some(0.0))),
        (ActivityLine::SyncingChanges, Err(())),
    ] {
        assert!(first.contains(&told), "{told:?} is not in {first:?}");
    }

    let (release, transfer) = pinning("release", 1, 2);
    pins.set(&release, transfer);
    assert_eq!(next_change(&mut bars).await, (ActivityLine::Pins, Ok(Some(0.0))));

    drop(pins);
    drop(moves);
    tokio::select! {
        biased;
        told = bars.next_counted() => panic!("every line ended: {:?}", told.value),
        () = std::future::ready(()) => {}
    }
}

/// Wait until `bar` tells `share`.
async fn bar_becomes(bar: &mut SyncingBarWatch, share: Option<f64>) {
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        loop {
            let told = bar.next_counted().await.expect("the store stays open").value;
            if told.expect("the picture batch is read") == share {
                return;
            }
        }
    })
    .await
    .unwrap_or_else(|_| panic!("the bar never told {share:?}"));
}

/// A picture that goes in one request counts by the bytes coven says it has
/// sent, and once storage has it nothing is counted.
#[test]
fn the_syncing_bar_counts_a_picture_sent_in_one_request() {
    use bae_records::test_fixtures::{library::RecordsFixture, test_records, PERSON_A};
    bae_views::test_storage::run_on_library_with_storage(
        crate::SCHEMA,
        async |store, storage, _originals| {
            let records = test_records(store);
            RecordsFixture::new().artist(PERSON_A, "Artist Name A").write(&records).await;
            let mut status = store.results(bae_sync_status::subscribe_sync_status(store));
            crate::followed::value_matching(&mut status, |next| !next.syncing()).await;

            // The request is held once coven has handed it the picture's
            // bytes, so the bar is full.
            let creations = std::sync::Arc::new(tokio::sync::Semaphore::new(0));
            storage.gate_creations(creations.clone()).await;
            let image = bae_records::DbPersonImage::stored_jpeg(PERSON_A);
            records.write_person_image(&image, b"portrait").await.unwrap();
            let mut bar = SyncingBarWatch::of(
                store.results(bae_views::subscribe_picture_bar(store)),
                store.subscribe_upload_transfers(),
                store.subscribe_pass_progress(),
            );
            bar_becomes(&mut bar, Some(1.0)).await;
            creations.add_permits(tokio::sync::Semaphore::MAX_PERMITS);
            bar_becomes(&mut bar, None).await;
        },
    );
}
