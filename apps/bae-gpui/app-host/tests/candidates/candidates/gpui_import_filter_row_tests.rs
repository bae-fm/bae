//! The filter row: typing, clearing, the narrowed count, and presses on the row.

use std::rc::Rc;

use bae_gpui_bae_kit::BridgeNarrowedCount;
use bae_gpui_import_window::{GpuiImportFilterRow, ImportListControls};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{point, px, AppContext, Modifiers, TestAppContext};

use super::stage::{actions, complete, entries, menu_state, with_menu, Stage};

/// The row over a field with `text`, its trailing buttons the list's menu.
async fn row(text: &'static str) -> Stage<GpuiImportFilterRow> {
    Stage::open(move |parts, log, window, cx| {
        let (theme, strings, stack) =
            (parts.theme.clone(), parts.strings.clone(), parts.stack.clone());
        let state = with_menu(menu_state(entries(0), complete()));
        let trailing = cx.new(|cx| {
            ImportListControls::new(state, actions(&log), theme.clone(), strings.clone(), stack, cx)
        });
        let edited = log.clone();
        cx.new(|cx| {
            GpuiImportFilterRow::new(
                text.to_owned(),
                None,
                trailing.into(),
                theme,
                strings,
                Rc::new(move |text, _, _| edited.borrow_mut().push(format!("edit {text}"))),
                window,
                cx,
            )
        })
    })
    .await
}

#[gpui::test]
async fn a_press_on_the_row_puts_the_caret_in_the_field(_cx: &mut TestAppContext) {
    let mut stage = row("").await;
    stage.layers.component.counted(WorkBudget::discrete("press the row"), |window| {
        window.visual.simulate_click(point(px(4.), px(18.)), Modifiers::none())
    });
    stage
        .layers
        .component
        .counted(WorkBudget::discrete("type a letter"), |window| window.type_text("t"));
    assert_eq!(stage.log(), ["edit t"]);
    stage.close();
}

#[gpui::test]
async fn clearing_empties_the_field(_cx: &mut TestAppContext) {
    let mut stage = row("tide").await;
    stage.press(WorkBudget::discrete("clear the filter"), "import-filter-clear");
    assert_eq!(stage.log(), ["edit "]);
    let clear = stage.layers.component.input.visual.debug_bounds("import-filter-clear");
    assert_eq!(clear, None);
    stage
        .layers
        .component
        .counted(WorkBudget::discrete("type a letter"), |window| window.type_text("a"));
    assert_eq!(stage.log(), ["edit ", "edit a"]);
    stage.close();
}

#[gpui::test]
async fn the_row_shows_the_narrowed_count(_cx: &mut TestAppContext) {
    let mut stage = row("tide").await;
    stage.change("core counts under the filter", |row, window, cx| {
        let narrowed = BridgeNarrowedCount { shown: 2, total: 14 };
        row.show("tide".into(), Some(narrowed), window, cx)
    });
    assert!(stage.words().contains(&"2 of 14".to_owned()), "{:?}", stage.words());
    stage.close();
}

#[gpui::test]
async fn a_press_on_the_menu_button_opens_the_menu(_cx: &mut TestAppContext) {
    let mut stage = row("").await;
    stage.press(WorkBudget::discrete("open the list's menu"), "import-list-menu");
    assert!(stage.words().contains(&"Newest first".to_owned()), "{:?}", stage.words());
    stage.close();
}
