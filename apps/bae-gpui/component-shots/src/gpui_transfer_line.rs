use bae_gpui::{GpuiTransferLine, TransferLineKind, TransferQueueLine};
use bae_gpui_bae_kit::{
    BridgeActivityLine, BridgeDownloadQueueActivity, BridgeQueueWait, BridgeTransferWait,
    BridgeUploadQueueActivity,
};
use bae_gpui_bae_kit_services::SyncActivityStore;
use bae_gpui_shots_harness::Scene;
use gpui::{AnyElement, App, AppContext, Entity, IntoElement, Window};

use crate::{
    gpui_activity::{batch, Show, Shown},
    gpui_transfer_queue_rate::{look, pauses, time_zone},
    scenes::{component, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 6] = [
    component("gpui.component.transfer-line.syncing", |window, cx| {
        draw(TransferLineKind::Syncing, show_syncing, window, cx)
    }),
    component("gpui.component.transfer-line.syncing-counted", |window, cx| {
        let shares = &[(BridgeActivityLine::SyncingChanges, 0.6)];
        drawn(TransferLineKind::Syncing, shares, show_syncing, window, cx)
    }),
    component("gpui.component.transfer-line.uploading", |window, cx| {
        let show: Show = |activity, cx| {
            let uploads =
                BridgeUploadQueueActivity { batch: batch(1, 3), wait: None, paused: false };
            activity.apply_uploads(Some(uploads), cx)
        };
        draw(TransferLineKind::Queue(TransferQueueLine::Uploads), show, window, cx)
    }),
    component("gpui.component.transfer-line.waiting", |window, cx| {
        let show: Show = |activity, cx| {
            let wait = Some(BridgeTransferWait::Metered);
            let uploads = BridgeUploadQueueActivity { batch: batch(1, 3), wait, paused: false };
            activity.apply_uploads(Some(uploads), cx)
        };
        draw(TransferLineKind::Queue(TransferQueueLine::Uploads), show, window, cx)
    }),
    component("gpui.component.transfer-line.paused", |window, cx| {
        let show: Show = |activity, cx| {
            let pins = BridgeDownloadQueueActivity {
                batch: batch(1, 3),
                wait: Some(BridgeQueueWait::Transfer { wait: BridgeTransferWait::Paused }),
                paused: true,
            };
            activity.apply_pins(Some(pins), cx)
        };
        draw(TransferLineKind::Queue(TransferQueueLine::Pins), show, window, cx)
    }),
    component("gpui.component.transfer-line.moving-to-this-mac", |window, cx| {
        let show: Show = |activity, cx| {
            let moving =
                BridgeDownloadQueueActivity { batch: batch(0, 1), wait: None, paused: false };
            activity.apply_moving_to_this_device(Some(moving), cx)
        };
        draw(TransferLineKind::Queue(TransferQueueLine::MovingToThisDevice), show, window, cx)
    }),
];

fn show_syncing(activity: &SyncActivityStore, cx: &mut App) {
    activity.apply_syncing(true, cx)
}

/// The line of `kind` with the preview's share of its queue's bar, none for a line with no queue.
fn draw(kind: TransferLineKind, show: Show, window: &mut Window, cx: &mut App) -> AnyElement {
    let share = match kind {
        TransferLineKind::Syncing | TransferLineKind::Metadata => None,
        TransferLineKind::Queue(queue) => Some((
            queue.line(),
            match queue {
                TransferQueueLine::Uploads => 0.4,
                TransferQueueLine::Pins => 0.3,
                TransferQueueLine::MovingToThisDevice => 0.2,
            },
        )),
    };
    drawn(kind, share.as_slice(), show, window, cx)
}

/// The line of `kind` with each of `shares` in its line's bar.
fn drawn(
    kind: TransferLineKind,
    shares: &[(BridgeActivityLine, f64)],
    show: Show,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let shown: Entity<(Shown, Entity<GpuiTransferLine>)> =
        window.use_keyed_state("transfer-line", cx, |_, cx| {
            let shown = Shown::new(show, shares, cx);
            let (activity, pauses, look) = (shown.activity.clone(), pauses(cx), look(cx));
            let zone = time_zone(cx);
            let line = cx.new(|cx| GpuiTransferLine::new(kind, activity, pauses, look, zone, cx));
            (shown, line)
        });
    let line = shown.read(cx).1.clone();
    preview(line).into_any_element()
}
