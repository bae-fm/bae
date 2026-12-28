use std::{
    cell::{Cell, OnceCell},
    rc::Rc,
    sync::Arc,
    time::Duration,
};

use bae_gpui_bae_kit::{
    bridge_words::DisplayError, BridgeCatalogPeopleState, BridgeCredited, BridgeCreditsEdit,
    BridgeError, BridgeErrorCategory, BridgeLookupCatalog, BridgePeopleListCount,
    BridgePeopleListRows, BridgePeopleListView,
};
use bae_gpui_components::{GpuiPickList, OpenWebPage};
use bae_gpui_fake_core::{FakeImages, FakePeople, FakePeopleFixtures};
use bae_gpui_library_kit::GpuiLibraryRow;
use bae_gpui_release_editing::GpuiPeoplePicker;
use bae_gpui_work_budgets::{credits_edit, WorkBudget};
use gpui::{Focusable, Pixels, TestAppContext};

use super::{
    host::{album_credits_of, change_album_people, hold_answers, opening, EditorHost},
    release_editor_interaction_tests::sent,
};
use crate::{component_window::ComponentWindow, test_strings::strings_in};
use bae_gpui_app_host::{
    credit_fixtures::{
        catalogs_answer, catalogs_find, field_of, found_people, library_finds, picked, search_list,
    },
    list_parts::scroll,
};

type Picker = GpuiPeoplePicker<FakePeople, FakeImages>;

struct Fixture {
    window: ComponentWindow<EditorHost<Picker>>,
    /// How many times the picker asked to be closed.
    closes: Rc<Cell<usize>>,
    /// The fake core the picker reads people from.
    people: Arc<FakePeople>,
}

/// The picker open on the album's `credits`, with the search field focused.
async fn open(credits: Vec<BridgeCredited>, fixtures: FakePeopleFixtures) -> Fixture {
    let mut form = opening();
    form.album_artists = field_of(&credits);
    let closes = Rc::new(Cell::new(0));
    let closed = closes.clone();
    let core = Rc::new(OnceCell::new());
    let kept = core.clone();
    let window = EditorHost::open(
        form,
        change_album_people,
        move |setup, window, cx| {
            let field = setup.form.snapshot().album_artists.clone();
            let open: OpenWebPage = Rc::new(|page, _, _| panic!("no test opens {page}"));
            let (services, people) = setup.people_services_keeping(fixtures, open, cx);
            assert!(kept.set(people).is_ok(), "the window builds its part once");
            let on_edit = setup.album_credits_edit();
            let on_close = Rc::new(move |_: &mut gpui::Window, _: &mut gpui::App| {
                closed.set(closed.get() + 1)
            });
            let stack = setup.stack.clone();
            let picker =
                GpuiPeoplePicker::new(field, services, stack, on_edit, on_close, window, cx);
            picker.search_field().update(cx, |editor, _| editor.freeze_caret());
            picker.search_field().focus_handle(cx).focus(window, cx);
            picker
        },
        |picker, form, _, cx| picker.set_field(form.snapshot().album_artists.clone(), cx),
    )
    .await;
    let people = core.get().expect("the window built the picker").clone();
    Fixture { window, closes, people }
}

impl Fixture {
    fn type_text(&mut self, text: &str) {
        self.window.type_keys_then_pass(text, Duration::ZERO);
    }

    /// Let `milliseconds` of the pauses pass, with the answers that arrive.
    fn pause(&mut self, milliseconds: u64) {
        self.window.app.cx.executor().advance_clock(Duration::from_millis(milliseconds));
        self.window.app.settle().unwrap();
    }

    /// The arguments of each call of `name`.
    fn called(&self, name: &str) -> Vec<String> {
        self.window.app.host.line.arguments(name)
    }

    /// How many rows load. Such a row paints no words: a screen reader reads it as a button
    /// with no name.
    fn loading_rows(&mut self) -> usize {
        self.window.input.activate_accessibility();
        self.window.app.settle().unwrap();
        let read = self.window.input.read_aria().into_iter();
        read.filter(|aria| aria["role"] == "Button" && aria["label"].is_null()).count()
    }

    /// Where the found row `id` draws its top.
    fn row_top(&mut self, id: &'static str) -> Pixels {
        let drawn = self.window.input.visual.debug_bounds(id);
        drawn.unwrap_or_else(|| panic!("{id} is not drawn")).origin.y
    }

    /// Scroll the found rows `by` further down, or up when it is negative, with the pointer
    /// over the row `over`.
    fn scroll(&mut self, over: &'static str, by: Pixels) {
        let at = self.window.input.visual.debug_bounds(over).expect("the row is drawn").center();
        scroll(&mut self.window.input, &mut self.window.app, at, by);
    }

    fn shows(&mut self, words: &str) -> bool {
        self.window.input.painted_words().iter().any(|painted| painted == words)
    }

    fn finish(self) {
        self.window.finish();
    }
}

#[gpui::test]
async fn a_late_answer_changes_no_row(_cx: &mut TestAppContext) {
    let mut fixtures = FakePeopleFixtures::default();
    library_finds(&mut fixtures, "Zed", &["Zed Arlen"]);
    library_finds(&mut fixtures, "Ann", &["Ann Vale"]);
    catalogs_find(&mut fixtures, "Zed", &["Zed Quill"], None);
    catalogs_find(&mut fixtures, "Ann", &["Ann Quill"], None);
    let mut picker = open(Vec::new(), fixtures).await;
    let line = picker.window.app.host.line.clone();

    // Both names' catalog calls wait. The fake answers equal calls in their arguments' order, so
    // "Ann", typed second, is answered before "Zed".
    line.hold("subscribe_catalog_people");
    picker.type_text("Zed");
    picker.pause(500);
    picker.window.input.shortcut("ctrl-a");
    picker.type_text("Ann");
    picker.pause(500);
    line.release("subscribe_catalog_people");
    picker.window.app.settle().unwrap();

    // The two calls, then the subscription that each answer opens.
    assert_eq!(
        picker.called("subscribe_catalog_people"),
        ["\"Zed\"", "\"Ann\"", "\"Ann\"", "\"Zed\""]
    );
    assert!(picker.shows("Ann Vale"));
    assert!(picker.shows("Ann Quill"));
    assert!(!picker.shows("Zed Arlen"));
    assert!(!picker.shows("Zed Quill"));
    picker.finish();
}

#[gpui::test]
async fn each_search_asks_once_for_the_settled_text(_cx: &mut TestAppContext) {
    let mut fixtures = FakePeopleFixtures::default();
    library_finds(&mut fixtures, "Mara", &["Mara Quill"]);
    catalogs_find(&mut fixtures, "Mara", &["Mara Quell"], None);
    let mut picker = open(Vec::new(), fixtures).await;
    picker.type_text("Mara");
    picker.window.app.settle().unwrap();

    let quiet = |label| WorkBudget::discrete(label).allow_draws(0, "nothing on screen changes");
    picker.window.app.counted(quiet("Wait short of the library's pause"), |app| {
        app.cx.executor().advance_clock(Duration::from_millis(199));
    });
    assert!(picker.called("subscribe_people_list_view").is_empty());

    picker.pause(1);
    assert_eq!(picker.called("subscribe_people_list_view").len(), 1);
    assert!(picker.called("subscribe_catalog_people").is_empty());

    picker.window.app.counted(quiet("Wait short of the catalogs' pause"), |app| {
        app.cx.executor().advance_clock(Duration::from_millis(299));
    });
    assert!(picker.called("subscribe_catalog_people").is_empty());

    picker.pause(1);
    // One call, and the subscription that its answer opens.
    assert_eq!(picker.called("subscribe_catalog_people"), ["\"Mara\"", "\"Mara\""]);
    assert!(picker.shows("Mara Quell"));
    picker.finish();
}

#[gpui::test]
async fn a_catalog_out_of_reach_keeps_the_librarys_rows(_cx: &mut TestAppContext) {
    let mut fixtures = FakePeopleFixtures::default();
    library_finds(&mut fixtures, "Mara", &["Mara Quill"]);
    let unreachable = vec![BridgeLookupCatalog::MusicBrainz, BridgeLookupCatalog::Discogs];
    catalogs_find(&mut fixtures, "Mara", &[], Some(unreachable));
    let mut picker = open(Vec::new(), fixtures).await;

    picker.type_text("Mara");
    picker.pause(500);

    assert!(picker.shows("Mara Quill"));
    assert!(picker.shows("bae cannot reach MusicBrainz or Discogs."));
    assert!(picker.shows("Add “Mara” as a new person"));
    picker.finish();
}

/// The picker on "Mara", where the library lists the people named `found`, once the catalogs'
/// read has given each of `answers` in turn, and the line that says a read failed.
async fn after_catalog_answers(
    found: &[&str],
    answers: [Option<BridgeCatalogPeopleState>; 2],
    cx: &mut TestAppContext,
) -> (Fixture, String) {
    let detail = "The catalogs stopped answering";
    let error = BridgeError::diagnostic(BridgeErrorCategory::Internal, detail);
    let strings = cx.update(|cx| strings_in("en-US").into_entity(cx));
    let line = cx.read(|cx| DisplayError::from_error(&error, strings.read(cx)));
    let mut fixtures = FakePeopleFixtures::default();
    library_finds(&mut fixtures, "Mara", found);
    let answers = answers.map(|answer| answer.ok_or_else(|| error.clone()));
    fixtures.editor.catalog_people.set("Mara".into(), answers.into());
    let mut picker = open(Vec::new(), fixtures).await;
    picker.type_text("Mara");
    picker.pause(500);
    (picker, line.expect("a failure to show").line)
}

#[gpui::test]
async fn catalogs_failure_shows_in_the_dropdown(cx: &mut TestAppContext) {
    let answered = catalogs_answer(&["Mara Quell", "Mara Quinn"], None);
    let (mut picker, line) =
        after_catalog_answers(&["Mara Quill"], [Some(answered), None], cx).await;

    let painted = picker.window.input.painted_words();
    assert_eq!(painted.iter().filter(|painted| **painted == line).count(), 1, "{painted:?}");
    assert!(!picker.shows("Mara Quell"));
    assert!(picker.window.shows("people-catalogs-failure-details"));
    assert!(picker.shows("Details"));
    assert_eq!(picker.loading_rows(), 0);

    picker.window.counted(credits_edit("Credit a library person"), |window| {
        window.click("people-found-mara-quill")
    });

    let added = BridgeCreditsEdit::Add { credit: picked("Mara Quill") };
    assert_eq!(picker.called("release_edit.change"), [sent(added)]);
    picker.finish();
}

#[gpui::test]
async fn the_dropdown_says_music_brainz_is_busy(_cx: &mut TestAppContext) {
    let searching = |musicbrainz_busy| BridgeCatalogPeopleState::Searching { musicbrainz_busy };
    let mut fixtures = FakePeopleFixtures::default();
    library_finds(&mut fixtures, "Mara", &[]);
    fixtures.editor.catalog_people.set("Mara".into(), vec![Ok(searching(false))]);
    let mut picker = open(Vec::new(), fixtures).await;
    picker.type_text("Mara");
    picker.pause(500);
    assert_eq!(picker.loading_rows(), 1);

    let people = picker.people.clone();
    let budget = WorkBudget::discrete("The catalogs' search finds MusicBrainz busy");
    picker.window.app.counted(budget, |_| people.answer_catalog_people("Mara", searching(true)));
    assert!(picker.shows("MusicBrainz is busy. Waiting…"));
    assert_eq!(picker.loading_rows(), 0);

    let budget = WorkBudget::discrete("MusicBrainz answers the catalogs' search again");
    picker.window.app.counted(budget, |_| people.answer_catalog_people("Mara", searching(false)));
    assert!(!picker.shows("MusicBrainz is busy. Waiting…"));
    assert_eq!(picker.loading_rows(), 1);
    picker.finish();
}

#[gpui::test]
async fn catalogs_answer_replaces_the_failure(cx: &mut TestAppContext) {
    let answered = catalogs_answer(&["Mara Quell"], None);
    let (mut picker, line) = after_catalog_answers(&[], [None, Some(answered)], cx).await;

    assert!(picker.shows("Mara Quell"));
    assert!(!picker.shows(&line));
    picker.finish();
}

#[gpui::test]
async fn two_removes_before_the_form_answers_keep_both(_cx: &mut TestAppContext) {
    let credits = vec![picked("Mara Quill"), picked("Juno Vale"), picked("Tomas Brell")];
    let mut picker = open(credits, FakePeopleFixtures::default()).await;
    let [first, second] = hold_answers(&mut picker.window);
    let view = picker.window.window;

    // Both presses land while the rows still show all three.
    picker.window.input.click("people-credit-0-remove");
    picker.window.input.click("people-credit-1-remove");
    first.send_blocking(()).unwrap();
    second.send_blocking(()).unwrap();
    picker.window.app.settle().unwrap();

    let left = picker.window.app.cx.read(|cx| album_credits_of(&view.read(cx).unwrap().form));
    assert_eq!(left, [picked("Tomas Brell")]);
    assert_eq!(picker.closes.get(), 0, "removing a credit keeps the dropdown open");
    assert!(!picker.shows("Juno Vale"));
    picker.finish();
}

#[gpui::test]
async fn catalogs_failure_details_open(cx: &mut TestAppContext) {
    let (mut picker, line) = after_catalog_answers(&[], [None, None], cx).await;

    let budget = WorkBudget::discrete("Open a failed catalog search's details")
        .allow_draws(3, "GPUI draws the press, the release and the alert");
    picker.window.counted(budget, |window| window.click("people-catalogs-failure-details"));

    // The alert keeps the last two words of each line together with a space that does not break.
    let words = picker.window.input.painted_words();
    let painted: Vec<_> = words.iter().map(|words| words.replace('\u{a0}', " ")).collect();
    for shown in [line.as_str(), "The catalogs stopped answering", "OK"] {
        assert!(painted.iter().any(|painted| painted == shown), "{shown}: {painted:?}");
    }
    picker.finish();
}

/// After a search that finds one person, the next text's search reads the rows the dropdown
/// lists at its tallest.
#[gpui::test]
async fn a_search_after_one_person_reads_the_rows_listed(_cx: &mut TestAppContext) {
    let names: Vec<_> = (10..22).map(|n| format!("Zed Arlen {n}")).collect();
    let mut fixtures = FakePeopleFixtures::default();
    library_finds(&mut fixtures, "Zed", &["Zed Arlen 10"]);
    library_finds(&mut fixtures, "Zed ", &names.iter().map(String::as_str).collect::<Vec<_>>());
    catalogs_find(&mut fixtures, "Zed", &[], None);
    let mut picker = open(Vec::new(), fixtures).await;
    picker.type_text("Zed");
    picker.pause(500);
    let read = picker.called("subscribe_people_list_view");

    picker.type_text(" ");
    picker.pause(500);

    let covering = GpuiLibraryRow::covering(GpuiPickList::FOUND_HEIGHT);
    let range = format!(", 0, {}", covering - 1);
    let next = &picker.called("subscribe_people_list_view")[read.len()..];
    assert!(next.len() == 1 && next[0].ends_with(&range), "{next:?}");
    assert!(picker.shows("Zed Arlen 11"));
    picker.finish();
}

#[gpui::test]
async fn a_person_who_arrives_above_leaves_the_pickers_rows_still(_cx: &mut TestAppContext) {
    let names: Vec<_> = (0..=200).map(|n| format!("Person {n}")).collect();
    let mut names: Vec<_> = names.iter().map(String::as_str).collect();
    let mut fixtures = FakePeopleFixtures::default();
    library_finds(&mut fixtures, "Person", &names[..200]);
    catalogs_find(&mut fixtures, "Person", &[], None);
    let mut picker = open(Vec::new(), fixtures).await;
    picker.type_text("Person");
    picker.pause(500);
    picker.scroll("people-found-person-2", GpuiLibraryRow::height() * 6.);
    let before = picker.row_top("people-found-person-8");

    // Person 200 arrives first among the people found. The search's count and its rows arrive
    // from separate reads.
    names.rotate_right(1);
    let list = search_list("Person");
    let rows = BridgePeopleListRows::ArtistSearch { rows: found_people(&names) };
    let total = names.len() as u64;
    picker.people.set_list(list.clone(), vec![Ok(rows.clone())]);
    picker.people.answer_count(&list, Ok(BridgePeopleListCount { rows: total, items: total }));
    picker.window.app.settle().unwrap();
    assert_eq!(picker.row_top("people-found-person-8"), before);
    picker
        .people
        .answer_window(&list, Ok(BridgePeopleListView { start: 0, rows, top_row_moved_by: 1 }));
    picker.window.app.settle().unwrap();
    assert_eq!(picker.row_top("people-found-person-8"), before);

    // Person 200 is among the rows above those in view.
    picker.scroll("people-found-person-8", -GpuiLibraryRow::height() * 7.);
    assert!(picker.window.shows("people-found-person-200"));
    picker.finish();
}

/// The picker on "Person", scrolled so that the last of `library` people is on top above the
/// catalogs' rows. The search's rows window contains each library person, as core's margin
/// around the rows on screen makes it. The last value is the height at which the list draws its
/// top row.
async fn with_the_last_person_on_top(library: &[&str]) -> (Fixture, Pixels) {
    let catalog: Vec<_> = (0..12).map(|n| format!("Catalog {n}")).collect();
    let mut fixtures = FakePeopleFixtures::default();
    library_finds(&mut fixtures, "Person", library);
    let catalog: Vec<_> = catalog.iter().map(String::as_str).collect();
    catalogs_find(&mut fixtures, "Person", &catalog, None);
    let mut picker = open(Vec::new(), fixtures).await;
    picker.type_text("Person");
    picker.pause(500);
    let top = picker.row_top("people-found-person-0");
    let above = library.len() - 1;
    picker.scroll("people-found-person-1", GpuiLibraryRow::height() * above as f32);
    let rows = BridgePeopleListRows::ArtistSearch { rows: found_people(library) };
    let list = search_list("Person");
    picker
        .people
        .answer_window(&list, Ok(BridgePeopleListView { start: 0, rows, top_row_moved_by: 0 }));
    picker.window.app.settle().unwrap();
    (picker, top)
}

const FOUR_PEOPLE: BridgePeopleListCount = BridgePeopleListCount { rows: 4, items: 4 };

/// Person 3 arrives first among the three people found, and the rows answer before the count
/// does. Core's window keeps the rows around those on screen, so a request for other rows in
/// view answers nothing new after that.
fn a_person_arrives_and_the_rows_answer(picker: &mut Fixture) {
    let list = search_list("Person");
    let names = ["Person 3", "Person 0", "Person 1", "Person 2"];
    let rows = BridgePeopleListRows::ArtistSearch { rows: found_people(&names) };
    picker.people.set_list(list.clone(), Vec::new());
    picker
        .people
        .answer_window(&list, Ok(BridgePeopleListView { start: 0, rows, top_row_moved_by: 1 }));
    picker.window.app.settle().unwrap();
}

#[gpui::test]
async fn a_count_that_answers_first_keeps_the_last_person_on_top(_cx: &mut TestAppContext) {
    let names = ["Person 0", "Person 1", "Person 2", "Person 3", "Person 4", "Person 5"];
    let (mut picker, top) = with_the_last_person_on_top(&names).await;
    assert_eq!(picker.row_top("people-found-person-5"), top);

    // Person 0 leaves, and the count answers before the rows do. Core's window keeps the rows
    // around those on screen, so a request for other rows in view answers nothing new here.
    let list = search_list("Person");
    picker.people.set_list(list.clone(), Vec::new());
    picker.people.answer_count(&list, Ok(BridgePeopleListCount { rows: 5, items: 5 }));
    picker.window.app.settle().unwrap();
    assert_eq!(picker.row_top("people-found-person-5"), top);

    let rows = BridgePeopleListRows::ArtistSearch { rows: found_people(&names[1..]) };
    picker.people.set_list(list.clone(), vec![Ok(rows.clone())]);
    picker
        .people
        .answer_window(&list, Ok(BridgePeopleListView { start: 0, rows, top_row_moved_by: -1 }));
    picker.window.app.settle().unwrap();
    assert_eq!(picker.row_top("people-found-person-5"), top);
    picker.finish();
}

#[gpui::test]
async fn rows_that_answer_first_keep_the_last_person_on_top(_cx: &mut TestAppContext) {
    let (mut picker, top) =
        with_the_last_person_on_top(&["Person 0", "Person 1", "Person 2"]).await;
    assert_eq!(picker.row_top("people-found-person-2"), top);

    a_person_arrives_and_the_rows_answer(&mut picker);
    assert_eq!(picker.row_top("people-found-person-2"), top);

    picker.people.answer_count(&search_list("Person"), Ok(FOUR_PEOPLE));
    picker.window.app.settle().unwrap();
    assert_eq!(picker.row_top("people-found-person-2"), top);
    picker.finish();
}

#[gpui::test]
async fn people_picker_rows_ahead_of_their_count_move_no_row_at_the_end(_cx: &mut TestAppContext) {
    let names: Vec<_> = (0..=20).map(|n| format!("Person {n}")).collect();
    let mut names: Vec<_> = names.iter().map(String::as_str).collect();
    let mut fixtures = FakePeopleFixtures::default();
    library_finds(&mut fixtures, "Person", &names[..20]);
    catalogs_find(&mut fixtures, "Person", &[], None);
    let mut picker = open(Vec::new(), fixtures).await;
    picker.type_text("Person");
    picker.pause(500);
    // The catalogs find nobody, so the library's last person ends the list.
    picker.scroll("people-found-person-2", GpuiLibraryRow::height() * 20.);
    let before = picker.row_top("people-found-person-19");

    // Person 20 arrives first among the people found, and the rows answer before the count.
    names.rotate_right(1);
    let list = search_list("Person");
    let rows = BridgePeopleListRows::ArtistSearch { rows: found_people(&names) };
    picker.people.set_list(list.clone(), Vec::new());
    picker
        .people
        .answer_window(&list, Ok(BridgePeopleListView { start: 0, rows, top_row_moved_by: 1 }));
    picker.window.app.settle().unwrap();
    assert_eq!(picker.row_top("people-found-person-19"), before);

    let total = names.len() as u64;
    picker.people.answer_count(&list, Ok(BridgePeopleListCount { rows: total, items: total }));
    picker.window.app.settle().unwrap();
    assert_eq!(picker.row_top("people-found-person-19"), before);
    picker.finish();
}

#[gpui::test]
async fn a_scroll_before_the_count_answers_keeps_the_row_scrolled_to(_cx: &mut TestAppContext) {
    let (mut picker, top) =
        with_the_last_person_on_top(&["Person 0", "Person 1", "Person 2"]).await;
    a_person_arrives_and_the_rows_answer(&mut picker);

    picker.scroll("people-found-person-2", -GpuiLibraryRow::height());
    assert_eq!(picker.row_top("people-found-person-1"), top);

    picker.people.answer_count(&search_list("Person"), Ok(FOUR_PEOPLE));
    picker.window.app.settle().unwrap();
    assert_eq!(picker.row_top("people-found-person-1"), top);
    picker.finish();
}

#[gpui::test]
async fn a_catalogs_person_who_leaves_above_leaves_the_pickers_rows_still(
    _cx: &mut TestAppContext,
) {
    let catalog: Vec<_> = (0..20).map(|n| format!("Catalog {n}")).collect();
    let mut catalog: Vec<_> = catalog.iter().map(String::as_str).collect();
    let mut fixtures = FakePeopleFixtures::default();
    library_finds(&mut fixtures, "Person", &["Person 0", "Person 1"]);
    catalogs_find(&mut fixtures, "Person", &catalog, None);
    let mut picker = open(Vec::new(), fixtures).await;
    picker.type_text("Person");
    picker.pause(500);
    let top = picker.row_top("people-found-person-0");
    // Past the library's two people and three of the catalogs'.
    picker.scroll("people-found-person-1", GpuiLibraryRow::height() * 5.);
    assert_eq!(picker.row_top("people-catalog-catalog-3"), top);

    // The library links Catalog 1's record, so the catalogs' read drops them.
    catalog.retain(|name| *name != "Catalog 1");
    picker.people.answer_catalog_people("Person", catalogs_answer(&catalog, None));
    picker.window.app.settle().unwrap();
    assert_eq!(picker.row_top("people-catalog-catalog-3"), top);

    // Two leave at once, one above the row on top and one below the rows in view.
    catalog.retain(|name| !["Catalog 0", "Catalog 15"].contains(name));
    picker.people.answer_catalog_people("Person", catalogs_answer(&catalog, None));
    picker.window.app.settle().unwrap();
    assert_eq!(picker.row_top("people-catalog-catalog-3"), top);

    // Catalog 2 is the one row left between the library's people and the row that was on top.
    picker.scroll("people-catalog-catalog-3", -GpuiLibraryRow::height());
    assert_eq!(picker.row_top("people-catalog-catalog-2"), top);
    picker.finish();
}
