use bae_gpui::GpuiActivityButton;
use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory, BridgeSyncIndicator};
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
        draw(|activity, cx| indicator(activity, true, false, None, cx), window, cx)
    }),
    component("gpui.component.activity-button.attention", |window, cx| {
        let show: Show = |activity, cx| {
            let failure = BridgeError::diagnostic(BridgeErrorCategory::Internal, "dns error");
            indicator(activity, false, false, Some(failure), cx)
        };
        draw(show, window, cx)
    }),
    component("gpui.component.activity-button.paused", |window, cx| {
        draw(|activity, cx| indicator(activity, false, true, None, cx), window, cx)
    }),
];

fn indicator(
    activity: &SyncActivityStore,
    spins: bool,
    held: bool,
    failure: Option<BridgeError>,
    cx: &mut App,
) {
    activity.apply_indicator(
        BridgeSyncIndicator { spins, held, metadata_waiting: false, failure, full_disk: None },
        cx,
    );
}

fn draw(show: Show, window: &mut Window, cx: &mut App) -> AnyElement {
    let shown: Entity<(Shown, Entity<GpuiActivityButton>)> =
        window.use_keyed_state("activity-button", cx, |window, cx| {
            let shown = Shown::new(show, &[], cx);
            let parts = shown.parts(window, cx);
            let pauses = pauses(cx);
            let button = cx.new(|cx| GpuiActivityButton::new(parts, pauses, window, cx));
            (shown, button)
        });
    let button = shown.read(cx).1.clone();
    preview(button).into_any_element()
}
