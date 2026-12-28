use bae_gpui::{GpuiTransferLine, TransferLineKind};
use bae_gpui_bae_kit::{
    BridgeActivityLine, BridgeDownloadQueueActivity, BridgeQueueWait, BridgeUploadQueueActivity,
    BridgeUploadQueueWait,
};
use bae_gpui_shots_harness::Scene;
use gpui::{AnyElement, App, AppContext, Entity, IntoElement, Window};

use crate::{
    gpui_activity::{batch, Show, Shown},
    gpui_transfer_queue_rate::{look, pauses, time_zone},
    scenes::{component, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 5] = [
    component("gpui.component.transfer-line.syncing", |window, cx| {
        draw(TransferLineKind::Syncing, |activity, cx| activity.apply_syncing(true, cx), window, cx)
    }),
    component("gpui.component.transfer-line.uploading", |window, cx| {
        let show: Show = |activity, cx| {
            let uploads =
                BridgeUploadQueueActivity { batch: batch(1, 3), wait: None, paused: false };
            activity.apply_uploads(Some(uploads), cx)
        };
        draw(TransferLineKind::Queue(BridgeActivityLine::Uploads), show, window, cx)
    }),
    component("gpui.component.transfer-line.waiting", |window, cx| {
        let show: Show = |activity, cx| {
            let wait = Some(BridgeUploadQueueWait::Metered);
            let uploads = BridgeUploadQueueActivity { batch: batch(1, 3), wait, paused: false };
            activity.apply_uploads(Some(uploads), cx)
        };
        draw(TransferLineKind::Queue(BridgeActivityLine::Uploads), show, window, cx)
    }),
    component("gpui.component.transfer-line.paused", |window, cx| {
        let show: Show = |activity, cx| {
            let pins = BridgeDownloadQueueActivity {
                batch: batch(1, 3),
                wait: Some(BridgeQueueWait::Paused),
                paused: true,
            };
            activity.apply_pins(Some(pins), cx)
        };
        draw(TransferLineKind::Queue(BridgeActivityLine::Pins), show, window, cx)
    }),
    component("gpui.component.transfer-line.moving-to-this-mac", |window, cx| {
        let show: Show = |activity, cx| {
            let moving =
                BridgeDownloadQueueActivity { batch: batch(0, 1), wait: None, paused: false };
            activity.apply_moving_to_this_device(Some(moving), cx)
        };
        draw(TransferLineKind::Queue(BridgeActivityLine::MovingToThisDevice), show, window, cx)
    }),
];

fn draw(kind: TransferLineKind, show: Show, window: &mut Window, cx: &mut App) -> AnyElement {
    let shown: Entity<(Shown, Entity<GpuiTransferLine>)> =
        window.use_keyed_state("transfer-line", cx, |_, cx| {
            // The preview's share of each line's bar.
            let share = match kind {
                TransferLineKind::Syncing | TransferLineKind::Metadata => None,
                TransferLineKind::Queue(line) => Some((
                    line,
                    match line {
                        BridgeActivityLine::Uploads => 0.4,
                        BridgeActivityLine::Pins => 0.3,
                        BridgeActivityLine::MovingToThisDevice => 0.2,
                    },
                )),
            };
            let shown = Shown::new(show, share.as_slice(), cx);
            let (activity, pauses, look) = (shown.activity.clone(), pauses(cx), look(cx));
            let zone = time_zone(cx);
            let line = cx.new(|cx| GpuiTransferLine::new(kind, activity, pauses, look, zone, cx));
            (shown, line)
        });
    let line = shown.read(cx).1.clone();
    preview(line).into_any_element()
}
