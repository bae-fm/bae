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

/// A side of a tab, away from its name and count.
#[derive(Debug, Clone, Copy)]
enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

/// Press `tab`'s blank room on `side`, in the tabs at `width`.
async fn full_hit_area(width: f32, tab: BridgeTriageTab, side: Side) {
    let other = if tab == BridgeTriageTab::Pending {
        BridgeTriageTab::Done
    } else {
        BridgeTriageTab::Pending
    };
    let id = match tab {
        BridgeTriageTab::Pending => "import-tab-found",
        BridgeTriageTab::Done => "import-tab-imported",
        BridgeTriageTab::Skipped => "import-tab-skipped",
    };
    let mut stage = tabs(width).await;
    let bounds = stage
        .layers
        .component
        .input
        .visual
        .debug_bounds(id)
        .unwrap_or_else(|| panic!("{id} is drawn"));
    let middle = bounds.center();
    let at = match side {
        Side::Left => point(bounds.left() + px(2.), middle.y),
        Side::Right => point(bounds.right() - px(2.), middle.y),
        Side::Top => point(middle.x, bounds.top() + px(2.)),
        Side::Bottom => point(middle.x, bounds.bottom() - px(2.)),
    };
    stage.change("open another tab", |tabs, _, cx| {
        tabs.tab = other;
        cx.notify();
    });
    stage.layers.component.counted(WorkBudget::discrete("open a tab"), |window| {
        window.visual.simulate_click(at, Modifiers::none())
    });
    assert_eq!(open_tab(&mut stage), tab);
    stage.close();
}

/// One test of `full_hit_area` for each case.
macro_rules! full_hit_area_cases {
    ($($name:ident: $width:literal, $tab:expr, $side:expr;)*) => {
        mod full_hit_area {
            use super::*;

            $(
                #[gpui::test]
                async fn $name(_cx: &mut TestAppContext) {
                    super::full_hit_area($width, $tab, $side).await;
                }
            )*
        }
    };
}

full_hit_area_cases! {
    found_left_at_320: 320., BridgeTriageTab::Pending, Side::Left;
    found_right_at_320: 320., BridgeTriageTab::Pending, Side::Right;
    found_top_at_320: 320., BridgeTriageTab::Pending, Side::Top;
    found_bottom_at_320: 320., BridgeTriageTab::Pending, Side::Bottom;
    imported_left_at_320: 320., BridgeTriageTab::Done, Side::Left;
    imported_right_at_320: 320., BridgeTriageTab::Done, Side::Right;
    imported_top_at_320: 320., BridgeTriageTab::Done, Side::Top;
    imported_bottom_at_320: 320., BridgeTriageTab::Done, Side::Bottom;
    skipped_left_at_320: 320., BridgeTriageTab::Skipped, Side::Left;
    skipped_right_at_320: 320., BridgeTriageTab::Skipped, Side::Right;
    skipped_top_at_320: 320., BridgeTriageTab::Skipped, Side::Top;
    skipped_bottom_at_320: 320., BridgeTriageTab::Skipped, Side::Bottom;
    found_left_at_600: 600., BridgeTriageTab::Pending, Side::Left;
    found_right_at_600: 600., BridgeTriageTab::Pending, Side::Right;
    found_top_at_600: 600., BridgeTriageTab::Pending, Side::Top;
    found_bottom_at_600: 600., BridgeTriageTab::Pending, Side::Bottom;
    imported_left_at_600: 600., BridgeTriageTab::Done, Side::Left;
    imported_right_at_600: 600., BridgeTriageTab::Done, Side::Right;
    imported_top_at_600: 600., BridgeTriageTab::Done, Side::Top;
    imported_bottom_at_600: 600., BridgeTriageTab::Done, Side::Bottom;
    skipped_left_at_600: 600., BridgeTriageTab::Skipped, Side::Left;
    skipped_right_at_600: 600., BridgeTriageTab::Skipped, Side::Right;
    skipped_top_at_600: 600., BridgeTriageTab::Skipped, Side::Top;
    skipped_bottom_at_600: 600., BridgeTriageTab::Skipped, Side::Bottom;
    found_left_at_900: 900., BridgeTriageTab::Pending, Side::Left;
    found_right_at_900: 900., BridgeTriageTab::Pending, Side::Right;
    found_top_at_900: 900., BridgeTriageTab::Pending, Side::Top;
    found_bottom_at_900: 900., BridgeTriageTab::Pending, Side::Bottom;
    imported_left_at_900: 900., BridgeTriageTab::Done, Side::Left;
    imported_right_at_900: 900., BridgeTriageTab::Done, Side::Right;
    imported_top_at_900: 900., BridgeTriageTab::Done, Side::Top;
    imported_bottom_at_900: 900., BridgeTriageTab::Done, Side::Bottom;
    skipped_left_at_900: 900., BridgeTriageTab::Skipped, Side::Left;
    skipped_right_at_900: 900., BridgeTriageTab::Skipped, Side::Right;
    skipped_top_at_900: 900., BridgeTriageTab::Skipped, Side::Top;
    skipped_bottom_at_900: 900., BridgeTriageTab::Skipped, Side::Bottom;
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
    stage.keys("tab");
    stage.keys_within(WorkBudget::discrete("open the next tab with an arrow"), "right");
    assert_eq!(open_tab(&mut stage), BridgeTriageTab::Done);
    assert_eq!(stage.focused(), "Imported, 31");
    stage.close();
}
