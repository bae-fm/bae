//! What the whole release editor keeps as its parts' answers arrive.

use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, size, TestAppContext};

use super::{
    release_editor_interaction_tests_pressing::field_values,
    release_editor_stage::open,
    release_table_fixtures::{one_side, track_row},
};

const CARD: &str =
    "bae_gpui_release_editing::gpui_release_editor::release_editor_card::ReleaseEditorCard";

#[gpui::test]
async fn an_answer_for_the_tracks_leaves_the_card_as_it_was(_cx: &mut TestAppContext) {
    let mut window = open(one_side(vec![track_row(1)])).await;
    // Tall enough that the table below the card draws.
    window.input.resize(size(px(800.), px(1400.)));
    window.app.settle().unwrap();
    window.input("Focus the album's title", |window| window.click("album-title"));
    window.input.shortcut("end");
    window.input.type_text(" Live");
    window.app.settle().unwrap();

    let mut renamed = track_row(1);
    renamed.track.title = "Renamed Track".into();
    let view = window.window;
    let work = window.app.counted(WorkBudget::discrete("The tracks answer"), |app| {
        app.cx
            .update(|cx| {
                view.update(cx, |host, window, cx| {
                    host.part.update(cx, |editor, cx| {
                        editor.set_tracks(Some(one_side(vec![renamed])), window, cx)
                    })
                })
            })
            .unwrap();
    });

    let cards = work.values().filter_map(|window| window.renders.get(CARD));
    assert!(cards.flat_map(|cards| cards.values()).all(|&renders| renders <= 1), "{work:#?}");
    // The title has the keys still.
    window.input.type_text(" Set");
    let shown = field_values(&mut window);
    assert!(shown.iter().any(|value| value == "Renamed Track"), "{shown:?}");
    assert!(shown.iter().any(|value| value == "Northern Sound Live Set"), "{shown:?}");
    window.finish();
}
