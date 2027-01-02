use std::{
    rc::Rc,
    sync::{Arc, Mutex},
};

use bae_gpui_bae_kit::{
    diagnostics::BugReports, strings::DesktopTimeZone, theme::GpuiWindowTheme,
    BridgeDownloadTransferProgress, BridgeError, BridgeQueueWait, BridgeReleaseQueueRun,
    BridgeTransferWait, BridgeTransfersFastValue, BridgeTransfersFastValueChange,
    BridgeUploadQueueRun, BridgeUploadTransfer, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{DeviceTimeZone, LibrarySessionHandle, PreparedLibrary};
use bae_gpui_bae_kit_store::{DownloadStore, FastStream, LatestFeed, OutboxStore, UnansweredCount};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_services::{
    desktop_services::DesktopServices, output_store::OutputStore, outputs::Outputs,
};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use bae_gpui_storage_manager::{
    GpuiTransferQueueRate, QueuePauses, QueueStores, StorageBarLook, TransferQueue,
};
use bae_gpui_test_support::panicking_bug_reports;
use gpui::{AnyElement, App, AppContext, Entity, IntoElement, Window};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 6] = [
    component("gpui.component.transfer-queue-rate.uploads", |window, cx| {
        draw(uploads(None), window, cx)
    }),
    component("gpui.component.transfer-queue-rate.pins", |window, cx| {
        draw(TransferQueue::Downloads(release_run(None)), window, cx)
    }),
    component("gpui.component.transfer-queue-rate.exports", |window, cx| {
        draw(TransferQueue::Outputs(release_run(None)), window, cx)
    }),
    component("gpui.component.transfer-queue-rate.waiting", |window, cx| {
        draw(uploads(Some(BridgeTransferWait::Offline)), window, cx)
    }),
    component("gpui.component.transfer-queue-rate.retrying", |window, cx| {
        // 6:40 PM, at UTC.
        let wait = BridgeTransferWait::Retrying { at_ms: 67_200_000 };
        draw(uploads(Some(wait)), window, cx)
    }),
    component("gpui.component.transfer-queue-rate.paused", |window, cx| {
        draw(
            TransferQueue::Downloads(release_run(Some(BridgeQueueWait::Transfer {
                wait: BridgeTransferWait::Paused,
            }))),
            window,
            cx,
        )
    }),
];

fn uploads(wait: Option<BridgeTransferWait>) -> TransferQueue {
    TransferQueue::Uploads(BridgeUploadQueueRun { wait, paused: false })
}

/// A download or export queue running the release the streams have values for.
pub(super) fn release_run(wait: Option<BridgeQueueWait>) -> BridgeReleaseQueueRun {
    let paused = wait == Some(BridgeQueueWait::Transfer { wait: BridgeTransferWait::Paused });
    BridgeReleaseQueueRun { wait, paused, active: Some(RELEASE.into()) }
}

const RELEASE: &str = "rel-1";

/// The look the storage bars' shots draw with.
pub(super) fn look(cx: &mut App) -> StorageBarLook {
    let strings = cx.new(|_| BaeShotLook::strings());
    StorageBarLook {
        strings,
        theme: GpuiWindowTheme::fixed(BaeShotLook::theme(), cx),
        report_bug: Rc::new(|bug| panic!("{bug}")),
    }
}

/// The zone the storage bars' shots word a time in: UTC.
pub(super) fn time_zone(cx: &mut App) -> Entity<DeviceTimeZone> {
    let time_zone = DeviceTimeZone::default();
    time_zone.set(Some(DesktopTimeZone::UTC));
    cx.new(|_| time_zone)
}

/// The pause calls of a fake library, which no shot presses.
pub(super) fn pauses(cx: &mut App) -> QueuePauses {
    let host = Arc::new(FakeBridgeHost::device_with_a_library());
    let handle =
        host.prepared(host.libraries[0].clone()).open(false).expect("the fake library opens");
    let outputs = handle.outputs();
    QueuePauses::new(
        LibrarySessionHandle::sync(handle.as_ref()),
        handle.downloads(),
        cx.new(|_| Outputs::new(outputs, panicking_bug_reports())),
        UnansweredCount::default(),
        |error, _| panic!("{error}"),
    )
}

/// A stream that answers once with `changes`.
pub(super) struct Answered<C>(Mutex<Vec<C>>);

impl<C> Answered<C> {
    pub(super) fn new(changes: Vec<C>) -> Arc<Self> {
        Arc::new(Self(Mutex::new(changes)))
    }
}

impl<C: Send + 'static> FastStream for Answered<C> {
    type Change = C;

    async fn next(self: Arc<Self>) -> Result<Vec<Self::Change>, BridgeError> {
        let changes = std::mem::take(&mut *self.0.lock().expect("no reader panicked"));
        if changes.is_empty() {
            std::future::pending::<()>().await;
        }
        Ok(changes)
    }

    fn cancel(&self) {}
}

pub(super) fn answered(
    key: &str,
    value: BridgeTransfersFastValue,
) -> Arc<Answered<BridgeTransfersFastValueChange>> {
    let change =
        BridgeTransfersFastValueChange { key: key.as_bytes().to_vec(), value: Some(value) };
    Answered::new(vec![change])
}

/// The queues' stores with the boards' rates and percent, and the feeds that fill them.
pub(super) struct Streams {
    pub(super) stores: QueueStores,
    _sent: (
        LatestFeed<bae_gpui_bae_kit::BridgeReleaseUploadTransfer>,
        LatestFeed<BridgeUploadTransfer>,
    ),
    _pinned: LatestFeed<BridgeDownloadTransferProgress>,
    _exported: LatestFeed<u8>,
}

impl Streams {
    pub(super) fn new(cx: &mut App) -> Self {
        let stores = QueueStores {
            outbox: cx.new(|_| OutboxStore::new(false)),
            downloads: cx.new(|_| DownloadStore::default()),
            outputs: cx.new(|_| OutputStore::default()),
        };
        let reporter = BugReports::new(Arc::new(RecordingBugReporter::default()));
        let failed = |error: BridgeError, _: &mut App| panic!("{error}");
        let total = answered(
            "",
            BridgeTransfersFastValue::UploadTotal {
                transfer: BridgeUploadTransfer { bar: None, throughput_bps: 6_400_000 },
            },
        );
        let nothing = Answered::new(Vec::new());
        let sent =
            stores.outbox.read(cx).feed_transfers(nothing, total, reporter.clone(), failed, cx);
        let progress = BridgeDownloadTransferProgress {
            bytes_done: 1,
            bytes_total: 2,
            fraction: 0.5,
            throughput_bps: Some(3_100_000),
        };
        let pinned = stores.downloads.read(cx).release_progress().fed(
            answered(RELEASE, BridgeTransfersFastValue::Download { progress }),
            reporter.clone(),
            cx,
        );
        let exported = stores.outputs.read(cx).percents().fed(
            answered(RELEASE, BridgeTransfersFastValue::ExportPercent { percent: 42 }),
            reporter,
            failed,
            cx,
        );
        Self { stores, _sent: sent, _pinned: pinned, _exported: exported }
    }
}

fn draw(queue: TransferQueue, window: &mut Window, cx: &mut App) -> AnyElement {
    let shown: Entity<(Streams, Entity<GpuiTransferQueueRate>)> =
        window.use_keyed_state("queue", cx, |_, cx| {
            let streams = Streams::new(cx);
            let (stores, pauses, look) = (streams.stores.clone(), pauses(cx), look(cx));
            let zone = time_zone(cx);
            let row =
                cx.new(|cx| GpuiTransferQueueRate::new(queue, stores, pauses, look, zone, cx));
            (streams, row)
        });
    let row = shown.read(cx).1.clone();
    preview(GpuiTransferQueueRate::row(&row, window, cx)).into_any_element()
}
