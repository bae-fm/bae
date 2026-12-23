use std::{
    rc::Rc,
    sync::{Arc, Mutex},
};

use bae_gpui_bae_kit::{
    strings::DesktopTimeZone, theme::GpuiWindowTheme, BridgeDownloadTransferProgress, BridgeError,
    BridgePausedBy, BridgeQueueWait, BridgeReleaseQueueRun, BridgeTransfersFastValue,
    BridgeTransfersFastValueChange, BridgeUploadQueueRun, BridgeUploadQueueWait,
    BridgeUploadTransfer, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{LibrarySessionHandle, PreparedLibrary};
use bae_gpui_bae_kit_store::{DownloadStore, FastStream, LatestFeed, OutboxStore, UnansweredCount};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_services::{
    desktop_services::DesktopServices, output_store::OutputStore, outputs::Outputs,
};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use bae_gpui_storage_manager::{
    GpuiTransferQueueRate, QueuePauses, QueueStores, StorageBarLook, TransferQueue,
};
use gpui::{div, AnyElement, App, AppContext, Entity, IntoElement, ParentElement, Styled, Window};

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
        draw(uploads(Some(BridgeUploadQueueWait::Offline)), window, cx)
    }),
    component("gpui.component.transfer-queue-rate.retrying", |window, cx| {
        // 6:40 PM, at UTC.
        let wait = BridgeUploadQueueWait::Retrying { at_ms: 67_200_000 };
        draw(uploads(Some(wait)), window, cx)
    }),
    component("gpui.component.transfer-queue-rate.paused", |window, cx| {
        draw(TransferQueue::Downloads(release_run(Some(BridgeQueueWait::Paused))), window, cx)
    }),
];

fn uploads(wait: Option<BridgeUploadQueueWait>) -> TransferQueue {
    TransferQueue::Uploads(BridgeUploadQueueRun { wait })
}

/// A download or export queue running the release the streams have values for.
pub(super) fn release_run(wait: Option<BridgeQueueWait>) -> BridgeReleaseQueueRun {
    BridgeReleaseQueueRun { wait, active: Some(RELEASE.into()) }
}

const RELEASE: &str = "rel-1";

/// The person's pause of the uploads.
pub(super) const PAUSED_BY_PERSON: BridgeUploadQueueWait =
    BridgeUploadQueueWait::Paused { by: BridgePausedBy::Person };

/// The look the storage bars' shots draw with.
pub(super) fn look(cx: &mut App) -> StorageBarLook {
    let look = BaeShotLook::COMPONENT;
    let strings = cx.new(|_| look.strings());
    StorageBarLook {
        strings,
        theme: GpuiWindowTheme::fixed(look.theme(), cx),
        time_zone: DesktopTimeZone::UTC,
        report_bug: Rc::new(|bug| panic!("{bug}")),
    }
}

/// The pause calls of a fake library, which no shot presses.
pub(super) fn pauses(cx: &mut App) -> QueuePauses {
    let host = Arc::new(FakeBridgeHost::device_with_a_library());
    let handle =
        host.prepared(host.libraries[0].clone()).open(false).expect("the fake library opens");
    let outputs = handle.outputs(host);
    QueuePauses::new(
        LibrarySessionHandle::sync(handle.as_ref()),
        handle.downloads(),
        cx.new(|_| Outputs::new(outputs)),
        UnansweredCount::default(),
        |error, _| panic!("{error}"),
    )
}

/// A stream that answers once with `changes`.
struct Answered(Mutex<Vec<BridgeTransfersFastValueChange>>);

impl FastStream for Answered {
    type Change = BridgeTransfersFastValueChange;

    async fn next(self: Arc<Self>) -> Result<Vec<Self::Change>, BridgeError> {
        let changes = std::mem::take(&mut *self.0.lock().expect("no reader panicked"));
        if changes.is_empty() {
            std::future::pending::<()>().await;
        }
        Ok(changes)
    }

    fn cancel(&self) {}
}

fn answered(key: &str, value: BridgeTransfersFastValue) -> Arc<Answered> {
    let change =
        BridgeTransfersFastValueChange { key: key.as_bytes().to_vec(), value: Some(value) };
    Arc::new(Answered(Mutex::new(vec![change])))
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
        let reporter = Arc::new(RecordingBugReporter::default());
        let failed = |error: BridgeError, _: &mut App| panic!("{error}");
        let total = answered(
            "",
            BridgeTransfersFastValue::UploadTotal {
                transfer: BridgeUploadTransfer { bar: None, throughput_bps: 6_400_000 },
            },
        );
        let nothing = Arc::new(Answered(Mutex::default()));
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
            let row = cx.new(|cx| GpuiTransferQueueRate::new(queue, stores, pauses, look, cx));
            (streams, row)
        });
    let row = shown.read(cx).1.clone();
    let size = row.update(cx, |row, cx| row.size(window, cx));
    preview(div().w(size.width).h(size.height).child(row)).into_any_element()
}
