//! The Import section's split, with the list and a folder's details as slots, or with no
//! folder selected.

use bae_gpui_bae_kit::theme::{GpuiWindowTheme, ThemeSpace};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_import_window::{unselected_pane, ImportListSplit, IMPORT_PANE_FLOOR};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{
    div, px, AnyElement, AnyView, App, AppContext, Context, IntoElement, ParentElement, Pixels,
    Render, Styled, Window,
};

use crate::scenes::{component, preview, preview_slot, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.import-window.folder-picked", |window, cx| {
        section(Pane::Details, window, cx)
    }),
    component("gpui.component.import-window.no-selection", |window, cx| {
        section(Pane::Unselected, window, cx)
    }),
];

#[derive(Clone, Copy)]
enum Pane {
    Details,
    Unselected,
}

/// A slot that fills its side of the split, inside the side's inset.
struct Slot {
    label: &'static str,
    /// What a side's view leaves clear above it and beside it.
    inset: Pixels,
}

impl Render for Slot {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        // A grid's one cell stretches the slot to the side.
        div().size_full().grid().pt(self.inset).px(self.inset).child(preview_slot(self.label, cx))
    }
}

/// The pane while no folder is selected.
struct Unselected;

impl Render for Unselected {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let look = BaeShotLook::COMPONENT;
        div().size_full().child(unselected_pane(&look.strings(), look.theme(), cx))
    }
}

fn section(pane: Pane, window: &mut Window, cx: &mut App) -> AnyElement {
    let split = window.use_keyed_state("import-window-preview", cx, |_, cx| {
        let look = BaeShotLook::COMPONENT;
        let strings = cx.new(|_| look.strings());
        let theme = GpuiWindowTheme::fixed(look.theme(), cx);
        let list = AnyView::from(cx.new(|_| Slot { label: "Candidate list", inset: Pixels::ZERO }));
        let pane = match pane {
            // A folder's pane insets its own parts.
            Pane::Details => AnyView::from(
                cx.new(|_| Slot { label: "Folder details", inset: ThemeSpace::SECTION }),
            ),
            Pane::Unselected => AnyView::from(cx.new(|_| Unselected)),
        };
        ImportListSplit::new(list, pane, px(IMPORT_PANE_FLOOR), theme, strings, cx)
    });
    preview(div().w(px(1000.)).h(px(420.)).child(split)).into_any_element()
}
