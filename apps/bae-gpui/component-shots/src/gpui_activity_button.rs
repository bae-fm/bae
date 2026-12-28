use bae_gpui::GpuiActivityButton;
use bae_gpui_bae_kit::{
    BridgeActivityLine, BridgeActivityRing, BridgeError, BridgeErrorCategory, BridgeRingLine,
    BridgeSyncIndicator,
};
use bae_gpui_bae_kit_services::SyncActivityStore;
use bae_gpui_shots_harness::Scene;
use gpui::{AnyElement, App, AppContext, Entity, IntoElement, Window};

use crate::{
    gpui_activity::{Show, Shown},
    gpui_transfer_queue_rate::pauses,
    scenes::{component, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.activity-button.moving", |window, cx| {
        let show: Show = |activity, cx| {
            let ring = BridgeActivityRing::Fills { line: BridgeRingLine::Uploading };
            indicator(activity, Some(ring), false, None, cx)
        };
        draw(show, window, cx)
    }),
    component("gpui.component.activity-button.attention", |window, cx| {
        let show: Show = |activity, cx| {
            let failure = BridgeError::diagnostic(BridgeErrorCategory::Internal, "dns error");
            indicator(activity, None, false, Some(failure), cx)
        };
        draw(show, window, cx)
    }),
    component("gpui.component.activity-button.paused", |window, cx| {
        draw(|activity, cx| indicator(activity, None, true, None, cx), window, cx)
    }),
];

fn indicator(
    activity: &SyncActivityStore,
    ring: Option<BridgeActivityRing>,
    held: bool,
    failure: Option<BridgeError>,
    cx: &mut App,
) {
    activity.apply_indicator(
        BridgeSyncIndicator { ring, held, metadata_waiting: false, failure, full_disk: None },
        cx,
    );
}

fn draw(show: Show, window: &mut Window, cx: &mut App) -> AnyElement {
    let shown: Entity<(Shown, Entity<GpuiActivityButton>)> =
        window.use_keyed_state("activity-button", cx, |window, cx| {
            let shown = Shown::new(show, &[(BridgeActivityLine::Uploads, 0.49)], cx);
            let parts = shown.parts(window, cx);
            let pauses = pauses(cx);
            let button = cx.new(|cx| GpuiActivityButton::new(parts, pauses, window, cx));
            (shown, button)
        });
    let button = shown.read(cx).1.clone();
    preview(button).into_any_element()
}
