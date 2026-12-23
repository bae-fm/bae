use std::rc::Rc;

use bae_gpui_bae_kit::{BridgeSortDirection, BridgeSortField};
use bae_gpui_services::sort_criterion_choices::SortCriterionPill;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use bae_gpui_sort_pills::GpuiSortPill;
use gpui::{AnyElement, App, AppContext, Window};

use crate::{
    gpui_presentations::stack,
    scenes::{component, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.sort-pill.up", |window, cx| {
        draw(BridgeSortDirection::Ascending, false, window, cx)
    }),
    component("gpui.component.sort-pill.down", |window, cx| {
        draw(BridgeSortDirection::Descending, false, window, cx)
    }),
    component("gpui.component.sort-pill.removable", |window, cx| {
        draw(BridgeSortDirection::Descending, true, window, cx)
    }),
];

fn draw(
    direction: BridgeSortDirection,
    can_remove: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let strings = look.strings();
    let strings = cx.new(|_| strings);
    let pill = GpuiSortPill {
        criterion: SortCriterionPill {
            field: BridgeSortField::DateAdded,
            direction,
            taken_fields: Vec::new(),
        },
        can_remove,
        on_set_field: Rc::new(|_, _, _| {}),
        on_set_direction: Rc::new(|_, _, _| {}),
        on_remove: Rc::new(|_, _| {}),
        stack: stack(window, cx),
        theme: look.theme(),
    };
    preview(pill.element(&strings, window, cx))
}
