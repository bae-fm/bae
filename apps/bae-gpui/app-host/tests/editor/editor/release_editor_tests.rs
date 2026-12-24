//! What the whole release editor keeps as its parts' answers arrive.

use std::rc::Rc;

use bae_gpui_bae_kit::{bridge_words::LocalizedFailure, BridgeError};
use bae_gpui_release_editing::{
    ReleaseEditorActionRow, ReleaseFormCommand, ReleaseSave, ReleaseSaveRow,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, size, TestAppContext};

use crate::test_strings::strings_in;

use super::{
    release_editor_interaction_tests_pressing::field_values,
    release_editor_stage::{open, EditorWindow},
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

    assert!(work.values().all(|window| !window.renders.contains_key(CARD)), "{work:#?}");
    // The title has the keys still.
    window.input.type_text(" Set");
    let shown = field_values(&mut window);
    assert!(shown.iter().any(|value| value == "Renamed Track"), "{shown:?}");
    assert!(shown.iter().any(|value| value == "Northern Sound Live Set"), "{shown:?}");
    window.finish();
}

/// The card is cached at the height it laid out at, so a card that grows says so.
#[gpui::test]
async fn a_card_that_grows_moves_the_table_down(_cx: &mut TestAppContext) {
    let mut window = open(one_side(vec![track_row(1)])).await;
    window.input.resize(size(px(800.), px(1400.)));
    window.app.settle().unwrap();
    let title = |window: &mut EditorWindow| {
        let row = window.input.visual.debug_bounds("track-title-track-1");
        row.expect("the track shows").top()
    };
    let before = title(&mut window);

    let error = BridgeError::config("The disk is full".to_owned());
    let failed = ReleaseSaveRow {
        save: ReleaseSave { changed: false, cancel: Rc::new(|_, _| {}), save: Rc::new(|_, _| {}) },
        command: ReleaseFormCommand::Idle,
        notice: error.display_error(&strings_in("en-US")),
    };
    window.update("A save fails", |host, _, cx| {
        host.part
            .update(cx, |editor, cx| editor.set_actions(ReleaseEditorActionRow::Saving(failed), cx))
    });

    assert!(title(&mut window) > before);
    window.finish();
}
