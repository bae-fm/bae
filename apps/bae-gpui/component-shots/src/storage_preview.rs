//! The stores the storage cells' previews follow: an upload of `rel-shot-2`, a pin of
//! `rel-shot-1` and a move of the same release, and the chips' own transfers.

use std::{io, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports, theme::GpuiWindowTheme, BridgeDownloadTransferProgress,
    BridgeMoveToThisDeviceProgress, BridgeReleaseUploadTransfer, BridgeTransfersFastValue,
    BridgeTransfersFastValueChange, BridgeUploadBar, LibraryHome, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{ImageStore, PreparedLibrary, StorageManagerStore};
use bae_gpui_bae_kit_store::{DownloadStore, LatestFeed, OutboxStore, UnansweredCount};
use bae_gpui_fake_core::{
    FakeAppHandle, FakeBridgeHost, FakeDownloads, FakeLibrary, FakeOutbox, FakeStream, OwedAnswers,
    SettleStep,
};
use bae_gpui_fixtures::storage::StorageBoard;
use bae_gpui_services::desktop_services::DesktopServices;
use bae_gpui_shots_harness::{component_settle, BaeShotLook};
use bae_gpui_storage_cells::StorageChipParts;
use bae_gpui_test_support::Settling;
use gpui::{AnyWindowHandle, App, AppContext, Entity, Global, HeadlessAppContext, Window};

/// The line a preview's transfers answer on, and the feeds that fill its stores until the
/// capture ends. A capture draws one scene in its own app, so this global is that scene's.
struct Transfers {
    line: OwedAnswers,
    _feeds: (
        LatestFeed<BridgeReleaseUploadTransfer>,
        LatestFeed<BridgeDownloadTransferProgress>,
        LatestFeed<BridgeMoveToThisDeviceProgress>,
    ),
}

impl Global for Transfers {}

fn change(release: &str, value: BridgeTransfersFastValue) -> BridgeTransfersFastValueChange {
    BridgeTransfersFastValueChange { key: release.as_bytes().to_vec(), value: Some(value) }
}

/// The chips' parts over stores that hold `uploads`, `pins` and `moves`, each a release and
/// its fraction.
pub(super) fn chip_parts(
    uploads: &[(&str, f64)],
    pins: &[(&str, f64)],
    moves: &[(&str, f64)],
    window: &mut Window,
    cx: &mut App,
) -> StorageChipParts {
    chip_parts_on(OwedAnswers::default(), uploads, pins, moves, window, cx)
}

/// [`chip_parts`], whose transfers answer on `line`.
fn chip_parts_on(
    line: OwedAnswers,
    uploads: &[(&str, f64)],
    pins: &[(&str, f64)],
    moves: &[(&str, f64)],
    window: &mut Window,
    cx: &mut App,
) -> StorageChipParts {
    let parts = window.use_keyed_state("storage-preview", cx, |_, cx| {
        let outbox = FakeOutbox::new(&line);
        let downloads = FakeDownloads::new(&line);
        let moving = FakeStream::new(&line, "feed_download_transfers.moves");
        outbox.releases.owe(Ok(uploads
            .iter()
            .map(|&(release, fraction)| {
                let bar = BridgeUploadBar {
                    bytes_done: (902_000_000. * fraction) as u64,
                    bytes_total: 902_000_000,
                    fraction,
                };
                let transfer = BridgeReleaseUploadTransfer { bar, throughput_bps: 6_400_000 };
                change(release, BridgeTransfersFastValue::ReleaseUpload { transfer })
            })
            .collect()));
        downloads.releases.owe(Ok(pins
            .iter()
            .map(|&(release, fraction)| {
                let progress = BridgeDownloadTransferProgress {
                    bytes_done: (100_000_000. * fraction) as u64,
                    bytes_total: 100_000_000,
                    fraction,
                    throughput_bps: None,
                };
                change(release, BridgeTransfersFastValue::Download { progress })
            })
            .collect()));
        moving.owe(Ok(moves
            .iter()
            .map(|&(release, fraction)| {
                let progress = BridgeMoveToThisDeviceProgress {
                    file: None,
                    bytes_done: (100_000_000. * fraction) as u64,
                    bytes_total: 100_000_000,
                    fraction,
                };
                change(release, BridgeTransfersFastValue::MoveToThisDevice { progress })
            })
            .collect()));
        let outbox_store = cx.new(|_| OutboxStore::new(false));
        let download_store = cx.new(|_| DownloadStore::default());
        let reporter = BugReports::new(Arc::new(RecordingBugReporter::default()));
        let failed = |error, _: &mut App| panic!("{error}");
        let (upload_feed, _) = outbox_store.read(cx).feed_transfers(
            outbox.releases,
            outbox.total,
            reporter.clone(),
            failed,
            cx,
        );
        let pin_feed = download_store.read(cx).release_progress().fed(
            downloads.releases,
            reporter.clone(),
            cx,
        );
        let move_feed = download_store
            .read(cx)
            .move_to_this_device_transfers()
            .fed(moving, reporter, failed, cx);
        cx.set_global(Transfers { line, _feeds: (upload_feed, pin_feed, move_feed) });
        StorageChipParts {
            outbox: outbox_store,
            downloads: download_store,
            home: cx.new(|_| LibraryHome::Cloud),
            strings: cx.new(|_| BaeShotLook::strings()),
            theme: GpuiWindowTheme::fixed(BaeShotLook::theme(), cx),
        }
    });
    parts.read(cx).clone()
}

/// The open library that the previews of the table and of the window read: a board's releases
/// over a fake core, whose answers [`settle_with_transfers`] delivers.
pub(super) struct PreviewLibrary {
    pub host: Arc<FakeBridgeHost>,
    pub library: Arc<FakeLibrary>,
    pub handle: Arc<FakeAppHandle>,
    pub chips: StorageChipParts,
    manager: Entity<StorageManagerStore>,
    images: ImageStore<FakeAppHandle>,
    unanswered: UnansweredCount,
}

impl PreviewLibrary {
    /// The store a scene's component reads the list and the selection from.
    pub(super) fn manager(&self) -> Entity<StorageManagerStore> {
        self.manager.clone()
    }

    /// The store a scene's component reads its covers from.
    pub(super) fn images(&self) -> ImageStore<FakeAppHandle> {
        self.images.clone()
    }

    /// Counts the reads that wait for the fake core's answers.
    pub(super) fn unanswered(&self) -> UnansweredCount {
        self.unanswered.clone()
    }
}

/// The library of `board`'s releases, with Field Recordings on its way to the cloud.
pub(super) fn preview_library(
    board: fn() -> StorageBoard,
    window: &mut Window,
    cx: &mut App,
) -> PreviewLibrary {
    let host = window.use_keyed_state("storage-preview-core", cx, |_, _| Arc::new(board().host()));
    let host = host.read(cx).clone();
    let uploads = [("rel-field-recordings", 0.62)];
    let chips = chip_parts_on(host.line.clone(), &uploads, &[], &[], window, cx);
    let opened = window.use_keyed_state("storage-preview-library", cx, |_, cx| {
        let library = host.libraries[0].clone();
        let handle = host.prepared(library.clone()).open(false).expect("the fake library opens");
        let unanswered = UnansweredCount::default();
        let reporter = BugReports::new(Arc::new(RecordingBugReporter::default()));
        let reads = handle.storage_manager_reads(reporter);
        let manager = cx.new(|_| {
            StorageManagerStore::new(reads, unanswered.clone(), |error| panic!("{error}"))
        });
        let images = ImageStore::new(handle.clone(), cx.background_executor().clone());
        cx.set_global(Covers(images.clone()));
        (library, handle, manager, images, unanswered)
    });
    let (library, handle, manager, images, unanswered) = opened.read(cx).clone();
    PreviewLibrary { host, library, handle, chips, manager, images, unanswered }
}

/// Settle a component, first delivering the transfers its preview stated if it built chip
/// parts.
pub(super) fn settle_with_transfers(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
) -> gpui::Result<()> {
    cx.run_until_parked();
    let line = cx.update(|cx| cx.try_global::<Transfers>().map(|transfers| transfers.line.clone()));
    if let Some(line) = line {
        while line.settle_step(0).map_err(io::Error::other)? == SettleStep::Delivered {
            cx.run_until_parked();
        }
    }
    component_settle(cx, window)
}

/// The covers of the library that a preview of the table or of the window reads.
struct Covers(ImageStore<FakeAppHandle>);

impl Global for Covers {}

/// What waits for the answers of the preview's library, if it has one.
pub(super) fn library_settling(cx: &mut HeadlessAppContext) -> Settling {
    cx.run_until_parked();
    cx.update(|cx| {
        let line = cx.try_global::<Transfers>().map(|transfers| transfers.line.clone());
        Settling::install(cx, line.unwrap_or_default())
    })
}

/// Settle the table or the window over a preview's library: its frame asks for the covers,
/// which decode before the picture.
pub(super) fn settle_library(
    settling: &Settling,
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
) -> gpui::Result<()> {
    component_settle(cx, window)?;
    let covers = cx.update(|cx| cx.try_global::<Covers>().map(|covers| covers.0.clone()));
    let unanswered = |_: &App| covers.as_ref().map_or(0, ImageStore::unanswered_images);
    settling.wait_for_shot(cx, None, unanswered).map_err(io::Error::other)?;
    component_settle(cx, window)
}
