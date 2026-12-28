use bae_gpui_bae_kit::theme::GpuiWindowTheme;
use bae_gpui_bae_kit_store::RingShare;
use bae_gpui_components::GpuiProgressRing;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App, AppContext, IntoElement, Window};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.progress-ring.progress", |window, cx| {
        draw(RingShare::Fixed(0.4), window, cx)
    }),
    component("gpui.component.progress-ring.turning", |window, cx| {
        draw(RingShare::Turning, window, cx)
    }),
];

fn draw(share: RingShare, window: &mut Window, cx: &mut App) -> AnyElement {
    let ring = window.use_keyed_state("progress-ring", cx, |_, cx| {
        let theme = GpuiWindowTheme::fixed(BaeShotLook::theme(), cx);
        cx.new(|cx| {
            let mut ring = GpuiProgressRing::new(theme, cx);
            ring.show(share, cx);
            ring
        })
    });
    preview(ring.read(cx).clone()).into_any_element()
}
