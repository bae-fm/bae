//! What the whole release editor keeps as its parts' answers arrive.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, strings::LocalePreferences, text, BridgeError,
};
use bae_gpui_release_editing::{
    ReleaseEditorActionRow, ReleaseFormCommand, ReleaseSave, ReleaseSaveRow,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, size, TestAppContext};

use crate::test_strings::strings_in;

use super::{
    album_fixtures::untitled,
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

/// The card is cached, so the album's row draws again by itself.
#[gpui::test]
async fn an_album_that_arrives_or_goes_shows_in_the_row(_cx: &mut TestAppContext) {
    let mut window = open(one_side(vec![track_row(1)])).await;
    // The frame as GPUI last drew it; reading the painted words would draw every view again.
    let shows =
        |window: &mut EditorWindow| window.input.visual.debug_bounds("album-picker").is_some();
    assert!(!shows(&mut window));

    for (name, album) in [("An album arrives", Some(untitled(None))), ("The album goes away", None)]
    {
        let view = window.window;
        let shown = album.is_some();
        window.app.counted(WorkBudget::discrete(name), |app| {
            app.cx
                .update(|cx| {
                    view.update(cx, |host, _, cx| {
                        host.part.update(cx, |editor, cx| editor.set_album(album, cx))
                    })
                })
                .unwrap();
        });
        assert_eq!(shows(&mut window), shown, "{name}");
    }
    window.finish();
}

#[gpui::test]
async fn an_open_editor_takes_a_new_language(_cx: &mut TestAppContext) {
    let mut window = open(one_side(vec![track_row(1)])).await;
    window.input.resize(size(px(800.), px(1400.)));
    window.input.activate_accessibility();
    window.app.settle().unwrap();
    let names = |window: &mut EditorWindow| -> Vec<String> {
        let nodes = window.input.read_in_order();
        nodes.iter().filter_map(|node| node["aria"]["label"].as_str().map(str::to_owned)).collect()
    };
    // The title's field, the status picker and the card's Cancel.
    let in_language = |language: &str| {
        let strings = strings_in(language);
        [
            text!(&strings, Localizable, "Album title").into_owned(),
            text!(&strings, Localizable, "Status").into_owned(),
            text!(&strings, Localizable, "Cancel").into_owned(),
        ]
    };
    let shown = names(&mut window);
    for name in in_language("en-US") {
        assert!(shown.contains(&name), "{name}: {shown:?}");
    }

    let locales = LocalePreferences { languages: vec!["de".into()], ..Default::default() };
    window.update("The window takes a new language", |host, _, cx| {
        host.strings.update(cx, |strings, cx| strings.refresh(locales.resolve(), cx))
    });

    let shown = names(&mut window);
    for name in in_language("de") {
        assert!(shown.contains(&name), "{name}: {shown:?}");
    }
    window.finish();
}
