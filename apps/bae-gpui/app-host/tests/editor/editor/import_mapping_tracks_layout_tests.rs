//! Where a track's row puts its source and its title, and how the table takes a new answer.

use bae_gpui_bae_kit::{
    text, BridgeDurationClock, BridgeMappingContainer, BridgeMediumSide, BridgeSheetBound,
    BridgeSheetGroup, BridgeSheetLines, BridgeSheetSideChoice, BridgeTrackAudition,
    BridgeTrackSide, BridgeTrackSource, BridgeTrackTableRun, BridgeTrackTableSide,
};
use bae_gpui_fake_core::FakePeopleFixtures;
use bae_gpui_form_fields::FieldChrome;
use bae_gpui_release_editing::TrackColumns;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    point, px, size, Bounds, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, Pixels,
    TestAppContext,
};

use super::{
    release_editor_interaction_tests_pressing::field_values,
    release_table_fixtures::{
        assert_focus_order, assert_named_in_order, at_widths, one_side, open_table, open_table_in,
        played, preview, track_row, TableStage, TableWindow,
    },
};
use crate::test_strings::strings_in;

/// A table width with room for every column beyond its floor.
const WIDE: Pixels = px(840.);
const ROW: &str = "bae_gpui_release_editing::import_track_row::GpuiImportTrackRow";

fn bounds(window: &mut TableWindow, id: &'static str) -> Bounds<Pixels> {
    window.input.visual.debug_bounds(id).unwrap_or_else(|| panic!("{id} shows"))
}

/// What the table's record says once the first row's audio plays: the row's whole target.
fn previewed() -> String {
    let BridgeTrackAudition::Preview { audition } = track_row(1).audition else {
        panic!("the row previews its audio");
    };
    format!("preview {:?}", audition.target)
}

/// Where the table's columns start: its first heading's left edge.
fn leading_edge(window: &mut TableWindow) -> Pixels {
    let texts = window.input.painted_texts();
    let heading = texts.iter().find(|(text, _)| text == "Source").expect("the headings show");
    heading.1.left()
}

fn click_at(window: &mut TableWindow, position: gpui::Point<Pixels>) {
    window.app.counted(WorkBudget::discrete("Press Play"), |_| {
        window.input.visual.simulate_click(position, Modifiers::default());
    });
}

fn stage(window: &mut TableWindow, change: impl FnOnce(&mut TableStage)) {
    window.update("Change the page", |host, _, cx| {
        host.part.update(cx, |stage, cx| {
            change(stage);
            cx.notify();
        })
    });
}

at_widths!(async title_editor_fills_column:
    at_the_minimum => TrackColumns::minimum_table_width(),
    with_room_to_spare => WIDE,
);

async fn title_editor_fills_column(width: Pixels) {
    let columns = TrackColumns::resolved(width);
    let mut window =
        open_table(one_side(vec![track_row(1)]), width, FakePeopleFixtures::default()).await;
    let table = leading_edge(&mut window);
    let field = bounds(&mut window, "track-title-track-1");
    let leading = table + columns.source + TrackColumns::TRACK + TrackColumns::SPACING * 2.;
    // The field's box reaches out by the room beside its words.
    assert!((field.left() + FieldChrome::INLINE_PULL - leading).abs() < px(1.), "{field:?}");
    assert!((field.right() - (leading + columns.title)).abs() < px(1.), "{field:?}");
    window.finish();
}

/// The field drawn as `id` in the column that the heading `words` names, in Hebrew.
async fn field_under_heading(id: &'static str, words: &str) -> (Bounds<Pixels>, Bounds<Pixels>) {
    let sides = one_side(vec![track_row(1)]);
    let mut window = open_table_in("he", sides, WIDE, FakePeopleFixtures::default()).await;
    let texts = window.input.painted_texts();
    let heading = texts.iter().find(|(text, _)| text == words);
    let heading = heading.unwrap_or_else(|| panic!("{words} shows in {texts:?}")).1;
    let field = bounds(&mut window, id);
    window.finish();
    (field, heading)
}

#[gpui::test]
async fn an_inline_fields_words_start_at_the_columns_right_edge_in_hebrew(
    _cx: &mut TestAppContext,
) {
    let title = text!(strings_in("he"), Core, "ui.import.mapping.column.title").into_owned();
    let (field, heading) = field_under_heading("track-title-track-1", &title).await;
    // The field's box reaches out by the room beside its words.
    let edge = field.right() - FieldChrome::INLINE_PULL;
    assert!((edge - heading.right()).abs() < px(1.), "{field:?} {heading:?}");
}

#[gpui::test]
async fn an_album_artist_fields_words_start_at_the_columns_right_edge_in_hebrew(
    _cx: &mut TestAppContext,
) {
    let artist = text!(strings_in("he"), Core, "ui.import.mapping.column.artist").into_owned();
    let (field, heading) = field_under_heading("album-artist-field", &artist).await;
    let edge = field.right() - FieldChrome::INLINE_PULL;
    assert!((edge - heading.right()).abs() < px(1.), "{field:?} {heading:?}");
}

at_widths!(async playable_source_leads_the_row:
    at_the_minimum => TrackColumns::minimum_table_width(),
    with_room_to_spare => WIDE,
    at_1200 => px(1200.),
);

async fn playable_source_leads_the_row(width: Pixels) {
    let mut window =
        open_table(one_side(vec![track_row(1)]), width, FakePeopleFixtures::default()).await;
    let table = leading_edge(&mut window);
    let button = bounds(&mut window, "track-audition-track-1");
    assert!((button.left() - table).abs() < px(1.), "{button:?} {table:?}");
    click_at(&mut window, point(table + px(5.), button.center().y));
    assert_eq!(played(&mut window), [previewed()]);
    window.finish();
}

#[gpui::test]
async fn preview_state_keeps_row_geometry_stable(_cx: &mut TestAppContext) {
    let mut window =
        open_table(one_side(vec![track_row(1)]), WIDE, FakePeopleFixtures::default()).await;
    let ids = ["track-audition-track-1", "track-title-track-1"];
    let stopped = ids.map(|id| bounds(&mut window, id));
    click_at(&mut window, stopped[0].center());

    let mut playing = track_row(1);
    playing.audition = preview("track-1.flac", true);
    window.update("The preview starts", |host, window, cx| {
        host.part.update(cx, |stage, cx| {
            stage.table.update(cx, |table, cx| table.set_sides(one_side(vec![playing]), window, cx))
        })
    });

    assert_eq!(ids.map(|id| bounds(&mut window, id)), stopped);
    click_at(&mut window, stopped[0].center());
    assert_eq!(played(&mut window), [previewed(), "stop".into()]);
    window.finish();
}

/// A double click on a row's file plays it, and does nothing while the table takes no change.
#[gpui::test]
async fn a_table_that_takes_no_change_plays_no_double_click(_cx: &mut TestAppContext) {
    let mut window =
        open_table(one_side(vec![track_row(1)]), WIDE, FakePeopleFixtures::default()).await;
    let button = bounds(&mut window, "track-audition-track-1");
    let file = point(button.right() + px(20.), button.center().y);
    double_click(&mut window, file);
    assert_eq!(played(&mut window), [previewed()]);

    window.update("Turn the table off", |host, window, cx| {
        host.part.update(cx, |stage, cx| {
            stage.table.update(cx, |table, cx| table.set_enabled(false, window, cx))
        })
    });
    double_click(&mut window, file);
    assert_eq!(played(&mut window), [previewed()]);
    window.finish();
}

fn double_click(window: &mut TableWindow, position: gpui::Point<Pixels>) {
    let (button, modifiers) = (MouseButton::Left, Modifiers::default());
    window.app.counted(WorkBudget::discrete("Double-click a row's file"), |_| {
        window.input.visual.simulate_event(MouseDownEvent {
            position,
            button,
            modifiers,
            click_count: 2,
            first_mouse: false,
        });
        window.input.visual.simulate_event(MouseUpEvent {
            position,
            button,
            modifiers,
            click_count: 2,
        });
    });
}

/// A preview's start or stop reaches the table as an answer for the tracks, which renders the
/// one row whose state changed.
#[gpui::test]
async fn a_preview_edge_renders_its_row_alone(_cx: &mut TestAppContext) {
    let rows: Vec<_> = (1..=3).map(track_row).collect();
    let mut window = open_table(one_side(rows.clone()), WIDE, FakePeopleFixtures::default()).await;
    for previewing in [true, false] {
        let mut answer = rows.clone();
        answer[1].audition = preview("track-2.flac", previewing);
        let view = window.window;
        let work = window.app.counted(WorkBudget::discrete("A preview's edge"), |app| {
            app.cx
                .update(|cx| {
                    view.update(cx, |host, window, cx| {
                        host.part.update(cx, |stage, cx| {
                            stage.table.update(cx, |table, cx| {
                                table.set_sides(one_side(answer), window, cx)
                            })
                        })
                    })
                })
                .unwrap();
        });
        let renders: usize = work
            .values()
            .filter_map(|window| window.renders.get(ROW))
            .flat_map(|instances| instances.values())
            .sum();
        assert_eq!(renders, 1, "{work:#?}");
    }
    window.finish();
}

/// A length the source lists is read with what its help tag says of it.
#[gpui::test]
async fn a_listed_length_is_described(_cx: &mut TestAppContext) {
    let mut row = track_row(1);
    row.listed_length =
        Some(BridgeDurationClock { negative: false, hours: None, minutes: 3, seconds: 9 });
    let mut window = open_table(one_side(vec![row]), WIDE, FakePeopleFixtures::default()).await;
    window.input.activate_accessibility();
    window.app.settle().unwrap();
    let read = window.input.read_aria();
    let listed = read.iter().find(|node| node["description"] == "Listed length");
    let listed = listed.unwrap_or_else(|| panic!("the listed length is read: {read:#?}"));
    assert_eq!((&listed["role"], &listed["value"]), (&"Label".into(), &"3:09".into()));
    window.finish();
}

#[gpui::test]
async fn a_new_answer_keeps_the_focus_the_selection_and_the_top_row(_cx: &mut TestAppContext) {
    let rows: Vec<_> = (1..=30).map(track_row).collect();
    let mut window = open_table(one_side(rows.clone()), WIDE, FakePeopleFixtures::default()).await;
    stage(&mut window, |stage| stage.scroll.set_offset(point(px(0.), px(-410.))));
    window.input("Focus the field", |window| window.click("track-title-track-12"));
    window.input("Select the field's text", |window| window.shortcut("ctrl-a"));
    let field = bounds(&mut window, "track-title-track-12");

    let mut answer = rows;
    answer[11].listed_length =
        Some(BridgeDurationClock { negative: false, hours: None, minutes: 3, seconds: 9 });
    window.update("A new answer", |host, window, cx| {
        host.part.update(cx, |stage, cx| {
            stage.table.update(cx, |table, cx| table.set_sides(one_side(answer), window, cx))
        })
    });

    assert_eq!(bounds(&mut window, "track-title-track-12"), field);
    // The selection is still the whole title, so what is typed replaces it.
    window.input("Type over the selection", |window| window.type_text("Z"));
    let values = field_values(&mut window);
    assert!(values.iter().any(|value| value == "Z"), "{values:?}");
    assert!(!values.iter().any(|value| value == "Track Title 12"), "{values:?}");
    window.finish();
}

#[gpui::test]
async fn resize_draws_each_row_once(_cx: &mut TestAppContext) {
    let rows: Vec<_> = (1..=3).map(track_row).collect();
    let mut window = open_table(one_side(rows), px(1000.), FakePeopleFixtures::default()).await;
    let before = bounds(&mut window, "track-title-track-1").size.width;

    // A budget holds each view to one render in a draw, so no row is laid out twice.
    window.counted(WorkBudget::resize("Resize the window"), |window| {
        window.resize(size(px(900.), px(700.)))
    });
    stage(&mut window, |stage| stage.width = px(700.));

    assert!(bounds(&mut window, "track-title-track-1").size.width < before);
    window.finish();
}

#[gpui::test]
async fn track_sheet_source_is_partitioned_from_playable_rows(_cx: &mut TestAppContext) {
    let side = BridgeSheetSideChoice {
        side: BridgeMediumSide { medium: 1, side: 1 },
        heading: BridgeTrackSide::Disc { disc: 1 },
    };
    let sheet = BridgeSheetGroup {
        sheet_id: "descriptor.cue".into(),
        name: "descriptor.cue".into(),
        bound: BridgeSheetBound::Describes {
            container: BridgeMappingContainer {
                file_id: "image.flac".into(),
                name: "image.flac".into(),
            },
        },
        bound_audio: BridgeSheetLines::None,
        unbound_references: BridgeSheetLines::None,
        assigned: Some(side.clone()),
        side_choices: vec![side],
    };
    let mut row = track_row(1);
    row.source = BridgeTrackSource::SheetSlice {
        start: BridgeDurationClock { negative: false, hours: None, minutes: 10, seconds: 22 },
    };
    let sides = vec![BridgeTrackTableSide {
        side: BridgeTrackSide::Flat,
        runs: vec![BridgeTrackTableRun::Sheet { sheet, rows: vec![row] }],
    }];
    let mut window = open_table(sides, WIDE, FakePeopleFixtures::default()).await;

    let texts = window.input.painted_texts();
    let top = |words: &str| {
        let found = texts.iter().find(|(text, _)| text == words);
        found.unwrap_or_else(|| panic!("{words} shows in {texts:?}")).1.top()
    };
    assert!(top("descriptor.cue") < top("10:22"));
    window.finish();
}

#[gpui::test]
async fn each_row_names_its_controls_in_the_columns_order(_cx: &mut TestAppContext) {
    let rows = (1..=2).map(track_row).collect();
    let mut window = open_table(one_side(rows), WIDE, FakePeopleFixtures::default()).await;
    window.input.activate_accessibility();
    window.app.settle().unwrap();

    let row = [("Button", "Play"), ("TextInput", "Title"), ("Button", "Album artist")];
    let expected: Vec<_> = row.iter().chain(&row).copied().collect();
    assert_named_in_order(&mut window, &expected);
    assert_focus_order(&mut window, &expected);
    window.finish();
}
