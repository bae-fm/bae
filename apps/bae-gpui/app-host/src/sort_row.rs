//! The albums' sort row in a window of its own.

use std::rc::Rc;

use bae_gpui_bae_kit::BridgeSortField;
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter};
use bae_gpui_services::{
    sort_criterion_choices::SortCriterionChoices, sort_criterion_representable::SortCriteria,
};
use bae_gpui_sort_pills::GpuiSortCriteria;
use gpui::{div, Context, IntoElement, ParentElement, Render, Styled, Window};

use crate::layer_window::{LayerParts, LayerWindow};

/// The albums' sort row, which applies what each control asks for to its criteria.
pub struct SortRow {
    pub criteria: SortCriteria<BridgeSortField>,
    parts: LayerParts,
}

impl Render for SortRow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let row = cx.weak_entity();
        let (added, replaced, turned, removed) =
            (row.clone(), row.clone(), row.clone(), row.clone());
        let controls = GpuiSortCriteria {
            choices: SortCriterionChoices::new(&self.criteria),
            on_add: Rc::new(move |field, _, cx| {
                edit(&added, cx, |criteria| criteria.add(field));
            }),
            on_replace: Rc::new(move |field, with, _, cx| {
                edit(&replaced, cx, |criteria| criteria.replace(field, with).unwrap());
            }),
            on_set_direction: Rc::new(move |field, direction, _, cx| {
                edit(&turned, cx, |criteria| criteria.set_direction(field, direction).unwrap());
            }),
            on_remove: Rc::new(move |field, _, cx| {
                edit(&removed, cx, |criteria| criteria.remove(field));
            }),
            stack: self.parts.stack.clone(),
            theme: self.parts.theme.read(cx).theme(),
        }
        .element(&self.parts.strings, window, cx);
        let content = div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .child(controls)
            .child(self.parts.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.parts.root), cx)
    }
}

fn edit(
    row: &gpui::WeakEntity<SortRow>,
    cx: &mut gpui::App,
    change: impl FnOnce(&mut SortCriteria<BridgeSortField>),
) {
    row.update(cx, |row, cx| {
        change(&mut row.criteria);
        cx.notify();
    })
    .expect("the row is shown");
}

/// A window that shows the sort row in `language`, starting from the albums' default sort.
pub async fn sort_row(language: &'static str) -> LayerWindow<SortRow> {
    LayerWindow::open(language, |parts, _, cx| {
        focus::bind_keys(cx);
        SortRow { criteria: SortCriteria::default(), parts }
    })
    .await
}
