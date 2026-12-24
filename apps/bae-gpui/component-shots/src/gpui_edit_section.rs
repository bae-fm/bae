use bae_gpui_bae_kit::text_direction::TextDirection;
use bae_gpui_bae_kit_views::choice_group::{Choice, ChoiceGroup};
use bae_gpui_components::{GpuiSegmentedControl, Segment};
use bae_gpui_library_browse::{EditSectionOpening, GpuiEditSection};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App, Window};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.edit-section.section", |_, _| {
        draw(EditSectionOpening::Title("Linked to".into()))
    }),
    component("gpui.component.edit-section.language", |window, cx| {
        let group = ChoiceGroup {
            id: "language".into(),
            label: "Language".into(),
            selected: Some("English".into()),
            enabled: true,
            direction: TextDirection::LeftToRight,
            theme: BaeShotLook::COMPONENT.theme(),
        };
        let segments = ["English", "Svenska"]
            .map(|name| Segment { choice: Choice::new(name, name), icon: None })
            .into();
        let control = GpuiSegmentedControl { group, segments, fills_width: false }.element(
            |_, _, _| {},
            window,
            cx,
        );
        draw(EditSectionOpening::Language(control))
    }),
];

fn draw(opening: EditSectionOpening) -> AnyElement {
    preview(GpuiEditSection { opening, theme: BaeShotLook::COMPONENT.theme() })
}
