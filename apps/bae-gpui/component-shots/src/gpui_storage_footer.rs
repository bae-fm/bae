use bae_gpui_bae_kit::{BridgeQueueWait, BridgeTransferWait, BridgeUploadQueueRun};
use bae_gpui_bae_kit_services::StorageQueues;
use bae_gpui_shots_harness::Scene;
use bae_gpui_storage_manager::{GpuiStorageFooter, StorageSummary};
use gpui::{div, AnyElement, App, AppContext, Entity, ParentElement, Styled, Window};

use crate::{
    gpui_transfer_queue_rate::{look, pauses, release_run, time_zone, Streams},
    scenes::{component, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.storage-footer.releases-only", |window, cx| {
        draw(StorageQueues::default, window, cx)
    }),
    component("gpui.component.storage-footer.queues-moving", |window, cx| {
        draw(
            || StorageQueues {
                uploads: Some(BridgeUploadQueueRun { wait: None, paused: false }),
                downloads: Some(release_run(None)),
                outputs: Some(release_run(None)),
            },
            window,
            cx,
        )
    }),
    component("gpui.component.storage-footer.queues-held", |window, cx| {
        draw(
            || StorageQueues {
                uploads: Some(BridgeUploadQueueRun {
                    wait: Some(BridgeTransferWait::Offline),
                    paused: false,
                }),
                downloads: Some(release_run(Some(BridgeQueueWait::Transfer {
                    wait: BridgeTransferWait::Paused,
                }))),
                outputs: None,
            },
            window,
            cx,
        )
    }),
];

fn draw(queues: fn() -> StorageQueues, window: &mut Window, cx: &mut App) -> AnyElement {
    let shown: Entity<(Streams, Entity<GpuiStorageFooter>)> =
        window.use_keyed_state("footer", cx, |_, cx| {
            let streams = Streams::new(cx);
            let (stores, pauses, look) = (streams.stores.clone(), pauses(cx), look(cx));
            let queues = cx.new(|_| queues());
            let summary = Ok(StorageSummary { releases: 12, total_size: 4_800_000_000 });
            let zone = time_zone(cx);
            let footer = cx.new(|cx| {
                GpuiStorageFooter::new(Some(summary), queues, stores, pauses, look, zone, cx)
            });
            (streams, footer)
        });
    preview(div().w_full().child(shown.read(cx).1.clone()))
}
