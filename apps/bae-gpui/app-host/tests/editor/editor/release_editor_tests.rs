//! What the whole release editor keeps as its parts' answers arrive.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use bae_gpui_app_test_support::{click, HarnessWindow, WindowStep};
use bae_gpui_bae_kit::{
    bridge_labels_after, bridge_words::LocalizedFailure, strings::LocalePreferences, text,
    BridgeCandidateEditField, BridgeError, BridgeErrorCategory, BridgeLabelChange,
    BridgePressingFactEdit, BridgeTrackSide, BridgeTrackTableRun, BridgeTrackTableSide,
    BridgeValidationReason,
};
use bae_gpui_bae_kit_services::ReleaseFormChange;
use bae_gpui_fake_core::{
    FakeImages, FakeImporter, FakePeople, FakePeopleFixtures, FakeReleaseEdit, FakeReleaseEditing,
    ReleaseEditPart,
};
use bae_gpui_release_editing::{
    GpuiAlbumEdit, ReleaseEditorActionRow, ReleaseFormCommand, ReleaseSave, ReleaseSaveRow,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, size, Modifiers, MouseButton, TestAppContext};

use crate::{component_window::takes_clicks, test_strings::strings_in};

use super::{
    album_fixtures::untitled,
    release_editor_interaction_tests_pressing::{field_values, pick},
    release_editor_stage::{open, EditorWindow},
    release_table_fixtures::{change_track, one_side, open_table, track_row},
    saved_release_stage::{
        changed, error_line, reason_line, saved, SavedEditor, Shown, ALBUM, ALERT_CANCEL,
        ALERT_SAVE, CANCEL, RELEASE, SAVE,
    },
    sheet_caption_part::{container, one_line_sheet},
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
        save: ReleaseSave {
            changed: false,
            cancel: Rc::new(|_, _| {}),
            save: Rc::new(|_, _| {}),
            stop: None,
        },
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

/// What the fake library makes of saves: it refuses one that may not delete track data.
/// Returns the album titles of the forms it was given.
fn deletes_track_data(editing: &FakeReleaseEditing) -> Rc<RefCell<Vec<String>>> {
    let titles: Rc<RefCell<Vec<String>>> = Rc::default();
    let given = titles.clone();
    editing.answer_saves(move |form, accepts_track_data_loss| {
        given.borrow_mut().push(form.values.album_title.clone());
        if !accepts_track_data_loss {
            return Err(BridgeError::diagnostic(
                BridgeErrorCategory::TrackDataWouldBeLost,
                "2 tracks",
            ));
        }
        let mut written = form.clone();
        written.changed = false;
        Ok((ALBUM.into(), written))
    });
    titles
}

#[gpui::test]
async fn save_asks_before_deleting_track_data(_cx: &mut TestAppContext) {
    let titles = Rc::new(RefCell::new(None));
    let kept = titles.clone();
    let mut editor =
        SavedEditor::open_answering(saved(one_side(vec![track_row(1)])), changed, move |editing| {
            *kept.borrow_mut() = Some(deletes_track_data(editing))
        })
        .await;
    let titles = titles.take().expect("the editing was set up");
    editor.retitle("Saved title");

    editor.press_answering("Save", SAVE, 2);
    assert_eq!(editor.window.calls("save_release_edit"), [format!("{RELEASE}, false")]);
    assert!(editor.window.shows(ALERT_SAVE) && editor.window.shows(ALERT_CANCEL));
    editor.window.input.activate_accessibility();
    editor.window.app.settle().unwrap();
    editor.window.input.accessible_node("AlertDialog", "Delete track data?");
    assert!(editor.is_open());
    assert!(!editor.paints("Save failed"));

    editor.press_answering("Accept the loss", ALERT_SAVE, 2);
    assert_eq!(
        editor.window.calls("save_release_edit"),
        [format!("{RELEASE}, false"), format!("{RELEASE}, true")]
    );
    assert_eq!(*titles.borrow(), ["Saved title", "Saved title"]);
    assert!(!editor.is_open());
    editor.finish();
}

#[gpui::test]
fn sheet_size(_cx: &mut TestAppContext) {
    type Sheet = GpuiAlbumEdit<FakeReleaseEditing, FakeImporter, FakePeople, FakeImages>;
    let sheet = |width, height| Sheet::sheet_size(size(px(width), px(height)));
    assert_eq!(sheet(1600., 1000.), size(px(1100.), px(920.)));
    assert_eq!(sheet(820., 650.), size(px(760.), px(600.)));
    assert_eq!(sheet(700., 500.), size(px(700.), px(500.)));
}

#[gpui::test]
async fn save_commits_focused_field(_cx: &mut TestAppContext) {
    let titles = Rc::new(RefCell::new(None));
    let kept = titles.clone();
    let mut editor =
        SavedEditor::open_answering(saved(one_side(vec![track_row(1)])), changed, move |editing| {
            *kept.borrow_mut() = Some(deletes_track_data(editing))
        })
        .await;
    let titles = titles.take().expect("the editing was set up");
    editor.retitle("Focused title");
    editor.press_answering("Save", SAVE, 2);
    assert_eq!(*titles.borrow(), ["Focused title"]);
    editor.finish();
}

#[gpui::test]
async fn a_refused_field_text_stops_the_save(_cx: &mut TestAppContext) {
    let form = saved(one_side(vec![track_row(1)]));
    let mut editor = SavedEditor::open_answering(
        form,
        |before, edit| match edit {
            FakeReleaseEdit::Change(ReleaseFormChange::Field {
                field: BridgeCandidateEditField::AlbumTitle,
                ..
            }) => Err(BridgeError::config("The title is refused".to_owned())),
            _ => changed(before, edit),
        },
        |_| {},
    )
    .await;
    // A year that is taken changes the form, which turns Save on.
    editor.press("Focus the year", "album-year");
    editor.window.input.type_text("1999");
    editor.press_answering("Leave the year for the title", "album-title", 1);
    editor.window.input.type_text(" refused");

    // Core refuses the title as the field loses the focus, and again as Save stores it, and each
    // refusal and each turn of the controls draws.
    editor.press_answering("Save", SAVE, 6);
    assert!(editor.calls("save_release_edit").is_empty());
    // The notice names the refusal's category, and *Details* holds its words.
    assert!(editor.paints("Something went wrong with your settings."));
    assert!(editor.is_open());
    editor.finish();
}

/// Type `name` over the focused label name and press Return, without waiting for core.
fn name_label(input: &mut HarnessWindow, name: &'static str) {
    input.visual.update(|window, cx| {
        for step in [WindowStep::Key("ctrl-a"), WindowStep::Type(name), WindowStep::Key("enter")] {
            step.perform(window, cx);
        }
    });
}

#[gpui::test]
async fn saving_after_a_replaced_list(_cx: &mut TestAppContext) {
    let mut editor =
        SavedEditor::open_answering(saved(one_side(vec![track_row(1)])), changed, |editing| {
            editing.answer_saves(|form, _| Ok((ALBUM.into(), form.clone())))
        })
        .await;
    editor.retitle("Saved title");
    editor.press_answering("Focus the label's name", "label-name-0", 1);
    let save = editor.window.input.visual.debug_bounds(SAVE).expect("Save").center();

    let budget = WorkBudget::discrete("Name a label twice and save")
        .allow_draws(22, "GPUI draws each typed key, the press, the release and each answer");
    editor.window.counted(budget, |input| {
        // The second name is typed before core has the first.
        for name in ["Label X", "Label Y"] {
            name_label(input, name);
        }
        input
            .visual
            .update(|window, cx| click(save, MouseButton::Left, Modifiers::none(), 1, window, cx));
    });

    let replaced = BridgeLabelChange::Name { id: "label-Label A".into(), name: "Label Y".into() };
    let replaced = format!("{:?}", ReleaseFormChange::Labels(vec![replaced]));
    let changes = editor.calls("release_edit.change");
    assert_eq!(changes.last(), Some(&replaced), "{changes:?}");
    assert_eq!(editor.calls("save_release_edit").len(), 1);
    assert!(!editor.is_open());
    editor.finish();
}

#[gpui::test]
async fn a_refused_list_stays_shown(_cx: &mut TestAppContext) {
    let refusal = BridgeError::config("The label cannot be stored".to_owned());
    let refused = refusal.clone();
    let asked = Cell::new(false);
    let mut editor = SavedEditor::open_answering(
        saved(one_side(vec![track_row(1)])),
        move |before, edit| match edit {
            FakeReleaseEdit::Change(ReleaseFormChange::Labels(_)) if !asked.replace(true) => {
                Err(refused.clone())
            }
            _ => changed(before, edit),
        },
        |_| {},
    )
    .await;
    editor.retitle("Saved title");
    editor.leave_title();
    let [add, save] = ["add-label", SAVE]
        .map(|id| editor.window.input.visual.debug_bounds(id).expect(id).center());

    let budget = WorkBudget::discrete("Add two labels and save")
        .allow_draws(5, "GPUI draws each press, each release and each answer");
    editor.window.counted(budget, |input| {
        input.visual.update(|window, cx| {
            for position in [add, add, save] {
                click(position, MouseButton::Left, Modifiers::none(), 1, window, cx);
            }
        })
    });

    let added = format!("{:?}", ReleaseFormChange::Labels(vec![BridgeLabelChange::Add]));
    let changes = editor.calls("release_edit.change");
    assert_eq!(changes.iter().filter(|change| **change == added).count(), 2, "{changes:?}");
    assert!(editor.calls("save_release_edit").is_empty());
    assert!(editor.paints(&error_line(&refusal)));
    assert!(editor.is_open());
    editor.finish();
}

#[gpui::test]
async fn refuses_text_of_a_gone_label(_cx: &mut TestAppContext) {
    let mut editor = SavedEditor::open_answering(
        saved(one_side(vec![track_row(1)])),
        |before, edit| match edit {
            // The form that takes the text no longer has the label typed into.
            FakeReleaseEdit::Change(ReleaseFormChange::Labels(changes)) => {
                let rows = before.values.pressing.labels.iter().map(|row| row.label.clone());
                let rows = rows.filter(|label| label.id != "label-Label A").collect();
                bridge_labels_after(rows, changes.clone())?;
                changed(before, edit)
            }
            _ => changed(before, edit),
        },
        |_| {},
    )
    .await;
    editor.press_answering("Focus the label's name", "label-name-0", 1);
    editor.window.input.shortcut("ctrl-a");
    editor.window.input.type_text("New Imprint");

    let budget = WorkBudget::discrete("Return in a gone label");
    editor.window.counted(budget, |input| input.shortcut("enter"));

    assert!(editor.paints("That row no longer exists, so bae did not save your text."));
    assert!(editor.calls("save_release_edit").is_empty());
    editor.finish();
}

#[gpui::test]
async fn refuses_to_save_over_refused_track_title(_cx: &mut TestAppContext) {
    let mut editor = SavedEditor::open_answering(
        saved(one_side(vec![track_row(1), track_row(2)])),
        |before, edit| match edit {
            FakeReleaseEdit::Change(ReleaseFormChange::Track { id, .. }) if id == "track-1" => {
                Err(BridgeError::config("The title is refused".to_owned()))
            }
            FakeReleaseEdit::Change(change @ ReleaseFormChange::Track { .. }) => {
                let mut after = changed(before, edit)?;
                change_track(&mut after, change);
                after.changed_parts = [ReleaseEditPart::Tracks].into();
                Ok(after)
            }
            _ => changed(before, edit),
        },
        |_| {},
    )
    .await;
    // A year that is taken changes the form, which turns Save on.
    editor.press("Focus the year", "album-year");
    editor.window.input.type_text("1999");
    editor.window.input.activate_accessibility();
    // Each click also leaves a field, whose write core answers.
    editor.press_answering("Focus the first title", "track-title-track-1", 2);
    editor.window.input.shortcut("cmd-a");
    editor.window.input.shortcut("ctrl-a");
    editor.window.input.type_text("Refused title");
    editor.press_answering("Focus the second title", "track-title-track-2", 2);
    editor.window.input.shortcut("cmd-a");
    editor.window.input.shortcut("ctrl-a");
    let track_changes = |editor: &SavedEditor| {
        let changes = editor.window.calls("release_edit.change").into_iter();
        changes.filter(|change| change.starts_with("Track ")).count()
    };
    assert_eq!(track_changes(&editor), 1);

    // A screen reader presses Save before the typing pause ends. The focus stays in the second
    // title, so Save sends the refused title again and then the other.
    let budget = WorkBudget::discrete("Type a title and Save")
        .allow_draws(20, "GPUI draws each typed character, the press and each answer");
    editor.window.counted(budget, |input| {
        input.type_text("Stored title");
        input.screen_reader_click("Button", "Save");
    });
    assert_eq!(track_changes(&editor), 3);
    assert!(editor.calls("save_release_edit").is_empty());
    assert!(editor.is_open());
    assert!(editor.paints("Something went wrong with your settings."));
    assert!(editor.field_reads("Refused title"));
    assert!(editor.field_reads("Stored title"));
    editor.finish();
}

#[gpui::test]
async fn save_advances_the_form_cancel_returns_to(_cx: &mut TestAppContext) {
    let titles: Rc<RefCell<Vec<String>>> = Rc::default();
    let given = titles.clone();
    let mut editor = SavedEditor::open_in(
        Shown::Pane,
        saved(one_side(vec![track_row(1)])),
        changed,
        move |editing| {
            editing.answer_saves(move |form, _| {
                given.borrow_mut().push(form.values.album_title.clone());
                let mut written = form.clone();
                written.changed = false;
                Ok((ALBUM.into(), written))
            })
        },
    )
    .await;
    editor.retitle("Saved title");
    editor.press_answering("Save", SAVE, 3);
    assert_eq!(*titles.borrow(), ["Saved title"]);
    assert!(editor.field_reads("Saved title"));
    // Nothing differs from what was saved, so Cancel is off.
    editor.press("Cancel while nothing differs", CANCEL);
    assert_eq!(editor.calls("open_release_edit"), [RELEASE]);

    editor.retitle("Unsaved title");
    editor.leave_title();
    editor.press_answering("Cancel", CANCEL, 2);
    assert_eq!(editor.calls("open_release_edit"), [RELEASE, RELEASE]);
    assert!(editor.field_reads("Saved title"));
    // Nothing differs from what was saved, so Cancel is off.
    editor.window.input.click(CANCEL);
    editor.window.app.settle().unwrap();
    assert_eq!(editor.calls("open_release_edit"), [RELEASE, RELEASE]);
    editor.finish();
}

#[gpui::test]
async fn cancel_restores_saved_form(_cx: &mut TestAppContext) {
    let form = saved(one_side(vec![track_row(1)]));
    let mut editor = SavedEditor::open(form, |before, edit| {
        let mut after = changed(before, edit)?;
        if let FakeReleaseEdit::Change(ReleaseFormChange::PressingFact(
            BridgePressingFactEdit::Area { area },
        )) = edit
        {
            after.values.pressing.facts.area = area.clone();
        }
        Ok(after)
    })
    .await;
    editor.retitle("Edited title");
    editor.leave_title();
    let country = editor.window.popup_value("Country");
    editor.press_answering("Open the country menu", "country", 1);
    // Japan is below the menu's first screenful: typing its name brings its line into view.
    for character in "japan".chars() {
        editor
            .window
            .input("Type a country's name", |window| window.shortcut(&character.to_string()));
    }
    pick(&mut editor.window, "Choose a country", "Japan");
    assert_eq!(editor.window.popup_value("Country"), "Japan");

    editor.press_answering("Cancel", CANCEL, 2);
    assert!(editor.field_reads("Northern Sound"));
    assert_eq!(editor.window.popup_value("Country"), country);
    editor.finish();
}

#[gpui::test]
async fn changes_reach_core_in_order(_cx: &mut TestAppContext) {
    let form = saved(one_side(vec![track_row(1)]));
    let mut editor = SavedEditor::open(form, |before, edit| {
        let mut after = changed(before, edit)?;
        if after.values.album_title.is_empty() {
            after.invalid = Some(BridgeValidationReason::EmptyAlbumTitle);
        }
        Ok(after)
    })
    .await;
    editor.retitle("First title");
    editor.leave_title();
    editor.window.input.shortcut("end");
    editor.window.input.type_text("2");
    editor.press_answering("Leave the year", "album-title", 1);
    let changes = editor.calls("release_edit.change");
    assert_eq!(changes.len(), 2, "{changes:?}");
    assert!(changes[0].contains("First title"), "{changes:?}");
    assert!(changes[1].contains("19912"), "{changes:?}");
    assert!(editor.field_reads("First title") && editor.field_reads("19912"));
    let reason = reason_line(BridgeValidationReason::EmptyAlbumTitle);
    assert!(!editor.paints(&reason));

    // A blank title says why the form can't be saved, and the form stays changed.
    editor.window.input("Focus the album's title", |window| window.click("album-title"));
    editor.window.input.shortcut("cmd-a");
    editor.window.input.shortcut("ctrl-a");
    editor.window.input.shortcut("backspace");
    // The reason shows in a draw of its own.
    editor.press_answering("Leave the blank title", "album-year", 2);
    assert!(editor.paints(&reason));
    let cancel = editor.window.input.accessible_node("Button", "Cancel");
    assert!(takes_clicks(&cancel), "{cancel}");
    editor.finish();
}

/// A sheet over the tracks adds its caption above them and moves nothing else.
#[gpui::test]
async fn shared_cue_source_keeps_caption(_cx: &mut TestAppContext) {
    let rows = || vec![track_row(1), track_row(2)];
    let sheet = one_line_sheet(container("disc.flac", "Disc audio.flac"), Vec::new());
    let shared = vec![BridgeTrackTableSide {
        side: BridgeTrackSide::Flat,
        runs: vec![BridgeTrackTableRun::Sheet { sheet, rows: rows() }],
    }];
    let mut titles = Vec::new();
    for sides in [one_side(rows()), shared] {
        let mut table = open_table(sides, px(1000.), FakePeopleFixtures::default()).await;
        titles.push(
            ["track-title-track-1", "track-title-track-2"]
                .map(|id| table.input.visual.debug_bounds(id).expect("the track shows")),
        );
        table.finish();
    }
    let [files, shared] = titles.try_into().expect("two tables");

    assert!(shared[0].top() > files[0].top());
    assert_eq!(shared[1].top() - shared[0].top(), files[1].top() - files[0].top());
    assert_eq!(shared[0].left(), files[0].left());
}
