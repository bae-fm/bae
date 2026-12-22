use bae_gpui_bae_kit::text_direction::TextDirection;
use bae_gpui_bae_kit_views::choice_group::{Choice, ChoiceGroup};
use bae_gpui_components::{GpuiSegmentedControl, Segment};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App, Window};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.segmented-control.two-choices", |window, cx| {
        draw("Pairing", &["In person", "Send"], "Send", true, window, cx)
    }),
    component("gpui.component.segmented-control.three-choices", |window, cx| {
        draw("Sharing", &["Off", "Only me", "Everyone"], "Only me", true, window, cx)
    }),
    component("gpui.component.segmented-control.off", |window, cx| {
        draw("Sharing", &["Off", "Only me", "Everyone"], "Only me", false, window, cx)
    }),
];

fn draw(
    label: &'static str,
    labels: &[&'static str],
    selected: &'static str,
    enabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    preview(
        GpuiSegmentedControl {
            group: ChoiceGroup {
                id: "segments".into(),
                label: label.into(),
                selected: Some(selected.into()),
                enabled,
                direction: TextDirection::LeftToRight,
                theme: BaeShotLook::COMPONENT.theme(),
            },
            segments: labels
                .iter()
                .map(|&label| Segment { choice: Choice::new(label, label), icon: None })
                .collect(),
            fills_width: false,
        }
        .element(|_, _, _| {}, window, cx),
    )
}
