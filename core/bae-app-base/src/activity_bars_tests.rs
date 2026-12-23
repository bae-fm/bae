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

/// `release`'s pin has downloaded `bytes_done` of its `bytes_total`.
fn pinning(release: &str, bytes_done: u64, bytes_total: u64) -> (String, DownloadTransfer) {
    (
        release.to_string(),
        DownloadTransfer::Pin(
            DownloadTransferProgress::new(release, bytes_done, bytes_total).unwrap(),
        ),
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

    let moving = BTreeMap::from([(
        "second".to_string(),
        DownloadTransfer::MoveToThisDevice(MoveToThisDeviceTransferProgress::begin(40)),
    )]);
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
        (
            "second".to_string(),
            DownloadTransfer::MoveToThisDevice(MoveToThisDeviceTransferProgress::begin(40)),
        ),
    ]);

    let pins = kind_fractions(DownloadKind::Pin, &downloading);
    assert_eq!(pins.keys().collect::<Vec<_>>(), ["first"]);
    let moves = kind_fractions(DownloadKind::MoveToThisDevice, &downloading);
    assert_eq!(moves.keys().collect::<Vec<_>>(), ["second"]);
}

/// The watch's next change: its line, and its bar unless the line's read
/// failed.
async fn next_change(bars: &mut ActivityBarsWatch) -> (ActivityLine, Option<f64>) {
    let change = tokio::time::timeout(bae_util::test_channels::HANG_GUARD, bars.next_counted())
        .await
        .expect("a line tells its bar")
        .value;
    (change.line, change.bar.ok())
}

/// A line that ended leaves the other lines' bars running, and once the
/// three have ended the watch waits.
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
    let mut bars = ActivityBarsWatch::of(
        UploadBarWatch::of(store.results(uploads), store.subscribe_upload_transfers()),
        download(DownloadKind::Pin, &pins),
        download(DownloadKind::MoveToThisDevice, &moves),
    );
    let mut first = Vec::new();
    while first.len() < 3 {
        first.push(next_change(&mut bars).await);
    }
    for told in [
        (ActivityLine::Uploads, None),
        (ActivityLine::Pins, Some(0.0)),
        (ActivityLine::MovingToThisDevice, Some(0.0)),
    ] {
        assert!(first.contains(&told), "{told:?} is not in {first:?}");
    }

    let (release, transfer) = pinning("release", 1, 2);
    pins.set(&release, transfer);
    assert_eq!(next_change(&mut bars).await, (ActivityLine::Pins, Some(0.0)));

    drop(pins);
    drop(moves);
    tokio::select! {
        biased;
        told = bars.next_counted() => panic!("every line ended: {:?}", told.value),
        () = std::future::ready(()) => {}
    }
}
