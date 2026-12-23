//! The tabs over the list.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    strings::Strings, theme::GpuiWindowTheme, BridgeTriageTab, BridgeTriageTabCounts,
};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_import_window::{tab_name, GpuiImportTabs};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, point, px, size, AppContext, Context, Entity, IntoElement, Modifiers, ParentElement,
    Render, Styled, TestAppContext, Window,
};

use super::stage::Stage;
use crate::test_strings::english;

const IDS: [(&str, BridgeTriageTab); 3] = [
    ("import-tab-found", BridgeTriageTab::Pending),
    ("import-tab-imported", BridgeTriageTab::Done),
    ("import-tab-skipped", BridgeTriageTab::Skipped),
];

/// The tabs at `width`, which open the tab a press picks.
struct Tabs {
    tab: BridgeTriageTab,
    width: gpui::Pixels,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
}

impl Render for Tabs {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let weak = cx.weak_entity();
        div().w(self.width).child(GpuiImportTabs {
            tab: self.tab,
            counts: Some(BridgeTriageTabCounts { pending: 14, done: 31, skipped: 2 }),
            theme: self.theme.read(cx).theme(),
            strings: self.strings.clone(),
            on_select: Rc::new(move |tab, _, cx| {
                weak.update(cx, |tabs, cx| {
                    tabs.tab = tab;
                    cx.notify();
                })
                .expect("a drawn tab's strip lives");
            }),
        })
    }
}

async fn tabs(width: f32) -> Stage<Tabs> {
    let mut stage = Stage::open(move |parts, _, _, cx| {
        let (theme, strings) = (parts.theme.clone(), parts.strings.clone());
        cx.new(|_| Tabs { tab: BridgeTriageTab::Pending, width: px(width), theme, strings })
    })
    .await;
    stage.layers.component.input.resize(size(px(width.max(800.)), px(600.)));
    stage.settle();
    stage
}

fn open_tab(stage: &mut Stage<Tabs>) -> BridgeTriageTab {
    let view = stage.view.clone();
    stage.layers.component.app.cx.update(|cx| view.read(cx).tab)
}

/// Press each tab on the blank room on every side of its name and count.
async fn full_hit_area(width: f32) {
    let mut stage = tabs(width).await;
    for (id, tab) in IDS {
        let bounds = stage
            .layers
            .component
            .input
            .visual
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("{id} is drawn"));
        let middle = bounds.center();
        for at in [
            point(bounds.left() + px(2.), middle.y),
            point(bounds.right() - px(2.), middle.y),
            point(middle.x, bounds.top() + px(2.)),
            point(middle.x, bounds.bottom() - px(2.)),
        ] {
            let other = if tab == BridgeTriageTab::Pending {
                BridgeTriageTab::Done
            } else {
                BridgeTriageTab::Pending
            };
            stage.change("open another tab", |tabs, _, cx| {
                tabs.tab = other;
                cx.notify();
            });
            stage.layers.component.counted(WorkBudget::discrete("open a tab"), |window| {
                window.visual.simulate_click(at, Modifiers::none())
            });
            assert_eq!(open_tab(&mut stage), tab, "{id} at {at:?}");
        }
    }
    stage.close();
}

#[gpui::test]
async fn full_hit_area_at_320(_cx: &mut TestAppContext) {
    full_hit_area(320.).await;
}

#[gpui::test]
async fn full_hit_area_at_600(_cx: &mut TestAppContext) {
    full_hit_area(600.).await;
}

#[gpui::test]
async fn full_hit_area_at_900(_cx: &mut TestAppContext) {
    full_hit_area(900.).await;
}

#[test]
fn tab_names() {
    let strings = english();
    assert_eq!(tab_name(BridgeTriageTab::Pending, Some(14), &strings), "Found, 14");
    assert_eq!(tab_name(BridgeTriageTab::Done, Some(31), &strings), "Imported, 31");
    assert_eq!(tab_name(BridgeTriageTab::Skipped, None, &strings), "Skipped");
}

#[gpui::test]
async fn the_tabs_are_a_list_the_arrows_move_along(_cx: &mut TestAppContext) {
    let mut stage = tabs(420.).await;
    let found = stage.node("Tab", "Found, 14");
    assert_eq!(found["aria"]["selected"], true, "{found}");
    stage.keys("tab right");
    assert_eq!(open_tab(&mut stage), BridgeTriageTab::Done);
    assert_eq!(stage.focused(), "Imported, 31");
    stage.close();
}
