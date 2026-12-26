use crate::scenes::{component, preview, ComponentDraw};
use bae_gpui_bae_kit::{bridge_words::StatusTone, text};
use bae_gpui_bae_kit_views::StatusChip;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App};

pub(super) const SCENES: [Scene<ComponentDraw>; 6] = [
    component("gpui.component.status-chip.neutral", |_, cx| draw(StatusTone::Neutral, cx)),
    component("gpui.component.status-chip.accent", |_, cx| draw(StatusTone::Accent, cx)),
    component("gpui.component.status-chip.info", |_, cx| draw(StatusTone::Info, cx)),
    component("gpui.component.status-chip.success", |_, cx| draw(StatusTone::Success, cx)),
    component("gpui.component.status-chip.warning", |_, cx| draw(StatusTone::Warning, cx)),
    component("gpui.component.status-chip.danger", |_, cx| draw(StatusTone::Danger, cx)),
];

fn draw(tone: StatusTone, cx: &App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let strings = look.strings();
    preview(
        StatusChip {
            tone,
            label: text!(strings, Core, "core.sync.synced").into(),
            icon: None,
            solid: false,
        }
        .element(look.theme(), &strings, cx),
    )
}
