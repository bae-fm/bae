use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, BridgeError, BridgeErrorCategory, BridgePeopleListCount,
    BridgePeopleListView,
};
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_work_budgets::{
    person_merge_find, person_merge_find_again, person_merge_head, person_merge_open,
    person_merge_press, person_merge_preview, person_merge_retry,
};
use gpui::{point, px, ScrollDelta, ScrollEvent, TestAppContext};

use super::{
    merge_stage::{
        find, found_more, found_row, merge_fixtures, merge_key, open_merge, open_picked,
        open_question, preview, rows, semantics, shows, type_name, OTHER, QUESTION, WHICH_NAME,
    },
    person_stage::{head, PersonStage, PERSON},
};

#[gpui::test]
fn merge_opens_the_finder(cx: &mut TestAppContext) {
    let mut stage = PersonStage::open_merging(merge_fixtures(), cx);
    stage.press(Role::Popup, "More", cx);
    stage.click_within(Role::Text, "Merge…", person_merge_open(), cx);
    assert!(shows(&mut stage, "Merge Person Name with"), "{:?}", stage.words());
    // The finder's first read is of the rows its list covers at its tallest.
    let read = format!("{}, 0, 4", merge_key(""));
    assert_eq!(stage.calls("subscribe_people_list_view"), [read]);
    stage.close();
}

#[gpui::test]
fn typing_lists_the_people_found(cx: &mut TestAppContext) {
    let mut stage = open_merge(merge_fixtures(), cx);
    stage.work.take();
    type_name(&mut stage, "Composer 0", cx);
    person_merge_find("Composer 0".len()).check(&stage.work.take()).unwrap();
    for name in ["Composer 01", "Composer 02"] {
        assert!(shows(&mut stage, name), "{name} is not in {:?}", stage.words());
    }
    // Core leaves out the person the finder names: the page's own.
    let asked = stage.calls("subscribe_people_list_view").pop().unwrap();
    assert!(asked.starts_with(&merge_key("Composer 0")), "{asked}");
    stage.close();
}

#[gpui::test]
fn click_picks_the_person(cx: &mut TestAppContext) {
    let mut stage = open_merge(merge_fixtures(), cx);
    type_name(&mut stage, "Composer 0", cx);
    assert!(!semantics(&mut stage, Role::Button, "Merge…").enabled);
    let budget = person_merge_press("person-merge-pick");
    stage.click_within(Role::Button, &found_row("Composer 01"), budget, cx);
    assert!(semantics(&mut stage, Role::Button, "Merge…").enabled);
    stage.close();
}

#[gpui::test]
fn a_new_text_drops_the_picked_person(cx: &mut TestAppContext) {
    let mut fixtures = merge_fixtures();
    // The new text still finds the person picked before.
    find(&mut fixtures, "Composer 01", &[(OTHER, "Composer 01")]);
    let mut stage = open_picked(fixtures, cx);
    assert!(semantics(&mut stage, Role::Button, "Merge…").enabled);
    let picked = semantics(&mut stage, Role::Button, &found_row("Composer 01"));
    assert_eq!(picked.selected, Some(true));
    // The pick gave the found person's row the keyboard.
    stage.press(Role::Field, "Name", cx);
    stage.work.take();
    type_name(&mut stage, "1", cx);
    person_merge_find_again().check(&stage.work.take()).unwrap();
    let asked = stage.calls("subscribe_people_list_view").pop().unwrap();
    assert!(asked.starts_with(&merge_key("Composer 01")), "{asked}");
    let found = semantics(&mut stage, Role::Button, &found_row("Composer 01"));
    assert_ne!(found.selected, Some(true));
    assert!(!semantics(&mut stage, Role::Button, "Merge…").enabled);
    stage.close();
}

#[gpui::test]
fn merge_shows_the_preview(cx: &mut TestAppContext) {
    let mut stage = open_picked(merge_fixtures(), cx);
    stage.click_within(Role::Button, "Merge…", person_merge_preview(), cx);
    // The two people's counts, then the merged page's, as core returned them.
    for words in [QUESTION, WHICH_NAME, "24", "31", "2", "6", "25", "36"] {
        assert!(shows(&mut stage, words), "{words} is not in {:?}", stage.words());
    }
    stage.close();
}

#[gpui::test]
fn the_question_reads_both_people_then_the_names(cx: &mut TestAppContext) {
    let mut stage = open_picked(merge_fixtures(), cx);
    stage.window.activate_accessibility();
    stage.settle(cx);
    stage.press(Role::Button, "Merge…", cx);
    let read: Vec<_> = stage
        .window
        .read_aria()
        .into_iter()
        .filter_map(|aria| {
            let role = aria["role"].as_str()?.to_owned();
            let label = aria["label"].as_str()?.to_owned();
            matches!(role.as_str(), "Group" | "RadioButton").then_some((role, label))
        })
        .collect();
    let group = |name: &str| ("Group".to_owned(), name.to_owned());
    let radio = |name: &str| ("RadioButton".to_owned(), name.to_owned());
    let expected = [
        group("Person Name"),
        group("Composer 01"),
        group("Person Name"),
        radio("Person Name"),
        radio("Composer 01"),
    ];
    assert!(read.windows(expected.len()).any(|run| run == expected), "{read:?}");
    let chosen = stage.window.accessible_node("RadioButton", "Person Name");
    assert_eq!(chosen["aria"]["toggled"], "True", "{chosen}");
    assert_eq!(stage.window.focused_aria()["label"], "Merge");
    stage.close();
}

/// The name the merged card shows, which is painted before the last card's sections.
fn merged_name(stage: &mut PersonStage) -> String {
    let words = stage.words();
    let albums = words.iter().rposition(|word| word == "Albums").expect("the preview has albums");
    words[albums - 1].clone()
}

#[gpui::test]
fn choosing_the_other_name_renames_the_merged_page(cx: &mut TestAppContext) {
    let mut stage = open_question(merge_fixtures(), cx);
    assert_eq!(merged_name(&mut stage), "Person Name");
    let budget = person_merge_press("person-merge-keep");
    stage.click_within(Role::Radio, "Composer 01", budget, cx);
    assert_eq!(merged_name(&mut stage), "Composer 01");
    assert_eq!(semantics(&mut stage, Role::Radio, "Composer 01").selected, Some(true));
    stage.press(Role::Button, "Merge", cx);
    assert_eq!(stage.calls("merge_people"), [format!("{:?}", (PERSON, OTHER, "Other"))]);
    stage.close();
}

#[gpui::test]
fn enter_goes_on_and_merges(cx: &mut TestAppContext) {
    let mut stage = open_picked(merge_fixtures(), cx);
    stage.window.shortcut("enter");
    stage.settle(cx);
    assert!(shows(&mut stage, QUESTION), "{:?}", stage.words());
    stage.window.shortcut("enter");
    stage.settle(cx);
    assert_eq!(stage.calls("merge_people").len(), 1);
    assert!(!shows(&mut stage, WHICH_NAME));
    stage.close();
}

#[gpui::test]
fn cancel_closes_the_merge_question(cx: &mut TestAppContext) {
    let mut stage = open_question(merge_fixtures(), cx);
    let budget = person_merge_press("person-merge-cancel");
    stage.click_within(Role::Button, "Cancel", budget, cx);
    assert!(!shows(&mut stage, WHICH_NAME), "{:?}", stage.words());
    assert!(stage.calls("merge_people").is_empty());
    stage.close();
}

#[gpui::test]
fn a_late_answer_for_an_earlier_text_changes_no_row(cx: &mut TestAppContext) {
    let mut fixtures = merge_fixtures();
    find(&mut fixtures, "a", &[(OTHER, "Earlier Find")]);
    find(&mut fixtures, "ab", &[("person-3", "Later Find")]);
    let mut stage = open_merge(fixtures, cx);
    let line = stage.browse.line.clone();
    let reads = ["subscribe_people_list_view", "subscribe_people_list_count"];
    reads.iter().for_each(|read| line.hold(read));
    for text in ["a", "b"] {
        stage.window.type_text(text);
        cx.executor().advance_clock(std::time::Duration::from_millis(200));
        stage.window.visual.run_until_parked();
    }
    reads.iter().for_each(|read| line.release(read));
    stage.settle(cx);
    assert!(shows(&mut stage, "Later Find"), "{:?}", stage.words());
    assert!(!shows(&mut stage, "Earlier Find"), "{:?}", stage.words());
    stage.close();
}

#[gpui::test]
fn two_presses_on_merge_send_one_call(cx: &mut TestAppContext) {
    let mut stage = open_question(merge_fixtures(), cx);
    let at = stage.control(Role::Button, "Merge");
    stage.browse.line.hold("merge_people");
    for _ in 0..2 {
        stage.window.visual.simulate_click(at, Default::default());
        stage.window.visual.run_until_parked();
    }
    stage.browse.line.release("merge_people");
    stage.settle(cx);
    assert_eq!(stage.calls("merge_people").len(), 1);
    stage.close();
}

#[gpui::test]
fn the_finder_follows_the_persons_name(cx: &mut TestAppContext) {
    let mut stage = open_merge(merge_fixtures(), cx);
    type_name(&mut stage, "Composer 0", cx);
    stage.work.take();
    stage.people.answer_head(head(PERSON, "New Name"));
    stage.settle(cx);
    person_merge_head("person-merge-renamed").check(&stage.work.take()).unwrap();
    assert!(shows(&mut stage, "Merge New Name with"), "{:?}", stage.words());
    assert!(shows(&mut stage, "Composer 01"), "{:?}", stage.words());
    stage.close();
}

#[gpui::test]
fn the_finder_closes_when_the_person_leaves(cx: &mut TestAppContext) {
    let mut stage = open_merge(merge_fixtures(), cx);
    stage.work.take();
    stage.people.remove_person(PERSON);
    stage.settle(cx);
    person_merge_head("person-merge-person-gone").check(&stage.work.take()).unwrap();
    assert!(!shows(&mut stage, "Merge Person Name with"), "{:?}", stage.words());
    stage.close();
}

#[gpui::test]
fn a_person_who_leaves_closes_the_question(cx: &mut TestAppContext) {
    let mut stage = open_question(merge_fixtures(), cx);
    stage.people.answer_preview(PERSON, OTHER, None);
    stage.settle(cx);
    assert!(!shows(&mut stage, WHICH_NAME), "{:?}", stage.words());
    stage.close();
}

#[gpui::test]
fn a_failed_merge_keeps_the_sheet_and_the_choice(cx: &mut TestAppContext) {
    let mut fixtures = merge_fixtures();
    let failed = BridgeError::diagnostic(BridgeErrorCategory::DatabaseBusy, "the merge failed");
    fixtures.editor.merge.set((PERSON.into(), OTHER.into(), "Other".into()), vec![Err(failed)]);
    let mut stage = open_question(fixtures, cx);
    stage.press(Role::Radio, "Composer 01", cx);
    stage.press(Role::Button, "Merge", cx);
    assert!(stage.take_error().is_some());
    stage.settle(cx);
    assert_eq!(semantics(&mut stage, Role::Radio, "Composer 01").selected, Some(true));
    assert!(semantics(&mut stage, Role::Button, "Merge").enabled);
    stage.close();
}

#[gpui::test]
fn a_failed_preview_keeps_the_finder_and_merge_reads_again(cx: &mut TestAppContext) {
    let mut fixtures = merge_fixtures();
    let failed = BridgeError::diagnostic(BridgeErrorCategory::DatabaseBusy, "the read failed");
    fixtures.editor.preview.set((PERSON.into(), OTHER.into()), vec![Err(failed)]);
    let mut stage = open_question(fixtures, cx);
    assert!(stage.take_error().is_some());
    stage.settle(cx);
    assert!(shows(&mut stage, "Merge Person Name with"), "{:?}", stage.words());
    stage.press(Role::Button, "Merge…", cx);
    assert_eq!(stage.calls("subscribe_merge_preview").len(), 2);
    stage.close();
}

/// A person picked while the preview of the one picked before is still being read takes its
/// place: the question asks about the one picked last, and reads that preview alone.
#[gpui::test]
fn replacing_a_merge_preview_uses_the_selected_pair(cx: &mut TestAppContext) {
    let mut fixtures = merge_fixtures();
    let mut second = preview();
    second.second.head = head("person-3", "Composer 02");
    fixtures.editor.preview.set((PERSON.into(), "person-3".into()), vec![Ok(Some(second))]);
    let mut stage = open_picked(fixtures, cx);
    let row = found_row("Composer 02");
    // The fake answers a read only as the stage settles, so the first preview is still being read
    // when the second person is picked.
    for name in ["Merge…", row.as_str(), "Merge…"] {
        let at = stage.control(Role::Button, name);
        stage.window.visual.simulate_click(at, Default::default());
        stage.window.visual.run_until_parked();
    }
    assert_eq!(stage.calls("subscribe_merge_preview").len(), 2);
    stage.settle(cx);

    assert_eq!(semantics(&mut stage, Role::Radio, "Composer 02").selected, Some(false));
    assert!(!shows(&mut stage, "Composer 01"), "{:?}", stage.words());
    let open = stage.browse.line.snapshot().open_reads;
    let previews = open.iter().filter(|read| read.subscription.name == "subscribe_merge_preview");
    assert_eq!(previews.count(), 1, "{open:?}");
    stage.close();
}

/// The line that says why a read failed with `failed`.
fn why_line(stage: &PersonStage, failed: &BridgeError, cx: &TestAppContext) -> String {
    let why = stage.strings.read_with(cx, |strings, _| failed.display_error(strings));
    why.expect("a failed read has a line").line
}

/// Whether the window paints the line `why`.
fn says_why(stage: &mut PersonStage, why: &str) -> bool {
    // A block of text ties its last words together with a space that does not break.
    stage.words().iter().any(|painted| painted.replace('\u{a0}', " ") == why)
}

#[gpui::test]
fn failed_search_offers_retry(cx: &mut TestAppContext) {
    let mut fixtures = merge_fixtures();
    let failed = BridgeError::diagnostic(BridgeErrorCategory::DatabaseBusy, "the read failed");
    fixtures.lists.set(merge_key("x"), vec![Err(failed.clone())]);
    let mut stage = open_merge(fixtures, cx);
    type_name(&mut stage, "x", cx);
    let why = why_line(&stage, &failed, cx);
    assert!(says_why(&mut stage, &why), "{:?}", stage.words());
    // The failure has its details, and no person is listed beside it.
    stage.control(Role::Button, "Details");
    assert!(!shows(&mut stage, "Composer 01"), "{:?}", stage.words());
    stage.people.set_list(merge_key("x"), vec![Ok(rows(&[(OTHER, "Composer 01")]))]);
    let reads = stage.calls("subscribe_people_list_view").len();
    stage.click_within(Role::Button, "Retry", person_merge_retry(), cx);
    let asked = stage.calls("subscribe_people_list_view");
    assert_eq!(asked[reads..], [format!("{}, 0, 4", merge_key("x"))]);
    assert!(!says_why(&mut stage, &why), "{:?}", stage.words());
    assert!(shows(&mut stage, "Composer 01"), "{:?}", stage.words());
    stage.close();
}

#[gpui::test]
fn a_new_text_takes_the_failed_searches_words_away(cx: &mut TestAppContext) {
    let mut fixtures = merge_fixtures();
    let failed = BridgeError::diagnostic(BridgeErrorCategory::DatabaseBusy, "the read failed");
    fixtures.lists.set(merge_key("x"), vec![Err(failed.clone())]);
    find(&mut fixtures, "xy", &[(OTHER, "Composer 01")]);
    let mut stage = open_merge(fixtures, cx);
    type_name(&mut stage, "x", cx);
    let why = why_line(&stage, &failed, cx);
    assert!(says_why(&mut stage, &why), "{:?}", stage.words());

    stage.work.take();
    type_name(&mut stage, "y", cx);
    person_merge_find_again().check(&stage.work.take()).unwrap();
    assert!(!says_why(&mut stage, &why), "{:?}", stage.words());
    assert!(!shows(&mut stage, "Retry"), "{:?}", stage.words());
    assert!(shows(&mut stage, "Composer 01"), "{:?}", stage.words());
    stage.close();
}

#[gpui::test]
fn people_found_above_leave_the_top_person_in_place(cx: &mut TestAppContext) {
    let names: Vec<_> =
        (10..22).map(|n| (format!("person-{n}"), format!("Composer {n}"))).collect();
    let found: Vec<_> = names.iter().map(|(id, name)| (id.as_str(), name.as_str())).collect();
    let mut fixtures = merge_fixtures();
    find(&mut fixtures, "x", &found);
    let mut stage = open_merge(fixtures, cx);
    type_name(&mut stage, "x", cx);
    let over_the_list = stage.control(Role::Button, &found_row("Composer 11"));
    stage.window.wheel(over_the_list, point(0., -6.));
    stage.settle(cx);
    let held = stage.control(Role::Button, &found_row("Composer 14"));

    // A sync adds someone who sorts before everyone found.
    let found: Vec<_> = [("person-9", "Composer 09")].into_iter().chain(found).collect();
    found_more(&mut stage, "x", &found, cx);
    assert_eq!(stage.control(Role::Button, &found_row("Composer 14")), held);
    stage.window.wheel(over_the_list, point(0., 100.));
    stage.settle(cx);
    assert!(shows(&mut stage, "Composer 09"), "{:?}", stage.words());
    stage.close();
}

/// A search that replaces one which found a single person reads the rows the list shows at its
/// tallest, as the first read does.
#[gpui::test]
fn a_search_after_one_person_reads_the_rows_listed(cx: &mut TestAppContext) {
    let names: Vec<_> =
        (10..22).map(|n| (format!("person-{n}"), format!("Composer {n}"))).collect();
    let found: Vec<_> = names.iter().map(|(id, name)| (id.as_str(), name.as_str())).collect();
    let mut fixtures = merge_fixtures();
    find(&mut fixtures, "x", &found[..1]);
    find(&mut fixtures, "xy", &found);
    let mut stage = open_merge(fixtures, cx);
    let opening = stage.calls("subscribe_people_list_view").pop().unwrap();
    type_name(&mut stage, "x", cx);
    stage.work.take();

    type_name(&mut stage, "y", cx);

    // Two draws for the key, then the count and the rows, which the one read brings.
    person_merge_find(1).check(&stage.work.take()).unwrap();
    let asked = stage.calls("subscribe_people_list_view").pop().unwrap();
    assert_eq!(asked, opening.replace(&merge_key(""), &merge_key("xy")));
    assert!(shows(&mut stage, "Composer 13"), "{:?}", stage.words());
    stage.close();
}

#[gpui::test]
fn merge_finder_rows_ahead_of_their_count_move_no_row_at_the_end(cx: &mut TestAppContext) {
    let found: Vec<_> =
        (0..=40).map(|number| (format!("found-{number}"), format!("Found {number:02}"))).collect();
    let mut found: Vec<_> = found.iter().map(|(id, name)| (&**id, &**name)).collect();
    let mut fixtures = merge_fixtures();
    // The last person found arrives first, once the list is at its end.
    find(&mut fixtures, "Found", &found[..40]);
    let mut stage = open_merge(fixtures, cx);
    type_name(&mut stage, "Found", cx);
    let over = stage.control(Role::Button, &found_row("Found 01"));
    stage.window.visual.simulate_event(ScrollEvent {
        position: over,
        delta: ScrollDelta::Pixels(point(px(0.), px(-100_000.))),
        ..Default::default()
    });
    stage.settle(cx);
    let before = stage.window.placed_texts("Found ");
    assert_eq!(before.last().map(|(name, _)| name.as_str()), Some("Found 39"), "{before:?}");

    found.rotate_right(1);
    let key = merge_key("Found");
    let grown = rows(&found);
    stage.people.set_list(key.clone(), Vec::new());
    let view = BridgePeopleListView { start: 0, rows: grown };
    stage.people.answer_window(&key, Ok(view));
    stage.settle(cx);
    assert_eq!(stage.window.placed_texts("Found "), before);

    let total = found.len() as u64;
    stage.people.answer_count(&key, Ok(BridgePeopleListCount { rows: total, items: total }));
    stage.settle(cx);
    assert_eq!(stage.window.placed_texts("Found "), before);
    stage.close();
}
