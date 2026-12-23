use std::rc::Rc;

use bae_gpui_bae_kit::{BridgeSortDirection, BridgeSortField};
use bae_gpui_services::{
    sort_criterion_choices::{SortCriterionChoices, SortCriterionPill},
    sort_criterion_representable::SortCriterionField,
};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use bae_gpui_sort_pills::GpuiSortCriteria;
use gpui::{AnyElement, App, AppContext, Window};

use crate::{
    gpui_presentations::stack,
    scenes::{component, preview, ComponentDraw},
};

use BridgeSortDirection::{Ascending, Descending};
use BridgeSortField::{Artist, DateAdded, Title, Year};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.sort-criteria.one", |window, cx| {
        draw(&[(DateAdded, Descending)], window, cx)
    }),
    component("gpui.component.sort-criteria.two", |window, cx| {
        draw(&[(Artist, Ascending), (Year, Descending)], window, cx)
    }),
    component("gpui.component.sort-criteria.every-field", |window, cx| {
        let terms =
            [(Artist, Ascending), (Year, Descending), (Title, Ascending), (DateAdded, Descending)];
        draw(&terms, window, cx)
    }),
];

/// The sort row of `terms`, as the albums' sort offers it.
fn draw(
    terms: &[(BridgeSortField, BridgeSortDirection)],
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let taken = |field| terms.iter().map(|term| term.0).filter(|&other| other != field).collect();
    let pills = terms
        .iter()
        .map(|&(field, direction)| SortCriterionPill {
            field,
            direction,
            taken_fields: taken(field),
        })
        .collect();
    let available_fields = BridgeSortField::FIELDS
        .iter()
        .map(|&(field, _)| field)
        .filter(|field| !terms.iter().any(|term| term.0 == *field))
        .collect();
    let strings = look.strings();
    let strings = cx.new(|_| strings);
    let row = GpuiSortCriteria {
        choices: SortCriterionChoices { pills, available_fields },
        on_add: Rc::new(|_, _, _| {}),
        on_replace: Rc::new(|_, _, _, _| {}),
        on_set_direction: Rc::new(|_, _, _, _| {}),
        on_remove: Rc::new(|_, _, _| {}),
        stack: stack(window, cx),
        theme: look.theme(),
    };
    preview(row.element(&strings, window, cx))
}
