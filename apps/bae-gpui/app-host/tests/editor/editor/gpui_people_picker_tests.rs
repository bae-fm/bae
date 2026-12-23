use std::{cell::Cell, rc::Rc, time::Duration};

use bae_gpui_bae_kit::{BridgeCredited, BridgeLookupCatalog};
use bae_gpui_bae_kit_services::{ReleaseEditForm, ReleaseFormChange};
use bae_gpui_fake_core::{FakeImages, FakePeople, FakePeopleFixtures, FakeReleaseEditSnapshot};
use bae_gpui_release_editing::{CreditsEditAction, GpuiPeoplePicker};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{Focusable, TestAppContext};

use super::{
    host::{opening, EditorHost},
    people_fixtures::{catalogs_find, field_of, library_finds, picked},
};
use crate::component_window::ComponentWindow;

type Picker = GpuiPeoplePicker<FakePeople, FakeImages>;

struct Fixture {
    window: ComponentWindow<EditorHost<Picker>>,
    /// How many times the picker asked to be closed.
    closes: Rc<Cell<usize>>,
}

fn change(form: &mut FakeReleaseEditSnapshot, change: &ReleaseFormChange) {
    match change {
        ReleaseFormChange::AlbumPeople(people) => {
            form.values.album_person_assignments.clone_from(people)
        }
        other => panic!("the picker sends the album's people, not {other:?}"),
    }
}

/// The picker open on the album's `credits`, with the search field focused.
async fn open(credits: Vec<BridgeCredited>, fixtures: FakePeopleFixtures) -> Fixture {
    let mut form = opening();
    form.values.album_person_assignments = credits;
    let closes = Rc::new(Cell::new(0));
    let closed = closes.clone();
    let window = EditorHost::open(
        form,
        change,
        move |setup, window, cx| {
            let field = field_of(&setup.values.album_person_assignments);
            let services = setup.people_services(fixtures, cx);
            let (writer, latest) = (setup.writer.clone(), setup.credits.clone());
            let on_edit: CreditsEditAction = Rc::new(move |edit, window, cx| {
                let latest = latest.clone();
                let change = move |cx: &mut gpui::App| {
                    let mut people = latest(cx);
                    edit.apply(&mut people);
                    ReleaseFormChange::AlbumPeople(people)
                };
                drop(writer.send(change, window, cx));
            });
            let on_close = Rc::new(move |_: &mut gpui::Window, _: &mut gpui::App| {
                closed.set(closed.get() + 1)
            });
            let picker = GpuiPeoplePicker::new(field, services, on_edit, on_close, window, cx);
            picker.search_field().update(cx, |editor, _| editor.freeze_caret());
            picker.search_field().focus_handle(cx).focus(window, cx);
            picker
        },
        |picker, form, _, cx| picker.set_field(field_of(&form.edit().album_person_assignments), cx),
    )
    .await;
    Fixture { window, closes }
}

impl Fixture {
    fn type_text(&mut self, text: &str) {
        for character in text.chars() {
            self.window.input.type_text(&character.to_string());
        }
        self.window.app.cx.run_until_parked();
    }

    /// Let `milliseconds` of the pauses pass, with the answers that arrive.
    fn pause(&mut self, milliseconds: u64) {
        self.window.app.cx.executor().advance_clock(Duration::from_millis(milliseconds));
        self.window.app.settle().unwrap();
    }

    /// The arguments of each call of `name`.
    fn called(&self, name: &str) -> Vec<String> {
        let calls = self.window.app.host.line.calls().into_iter();
        calls.filter(|call| call.name == name).map(|call| call.arguments).collect()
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
    catalogs_find(&mut fixtures, "Zed", &["Zed Quill"], Vec::new());
    catalogs_find(&mut fixtures, "Ann", &["Ann Quill"], Vec::new());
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
    catalogs_find(&mut fixtures, "Mara", &["Mara Quell"], Vec::new());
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
    catalogs_find(&mut fixtures, "Mara", &[], unreachable);
    let mut picker = open(Vec::new(), fixtures).await;

    picker.type_text("Mara");
    picker.pause(500);

    assert!(picker.shows("Mara Quill"));
    assert!(picker.shows("bae cannot reach MusicBrainz or Discogs."));
    assert!(picker.shows("Add “Mara” as a new person"));
    picker.finish();
}

#[gpui::test]
async fn two_removes_before_the_form_answers_keep_both(_cx: &mut TestAppContext) {
    let credits = vec![picked("Mara Quill"), picked("Juno Vale"), picked("Tomas Brell")];
    let mut picker = open(credits, FakePeopleFixtures::default()).await;
    let (first, first_held) = async_channel::unbounded();
    let (second, second_held) = async_channel::unbounded();
    let view = picker.window.window;
    picker.window.app.cx.update(|cx| {
        view.update(cx, |host, _, _| host.held.extend([first_held, second_held])).unwrap();
    });

    // Both presses land while the rows still show all three.
    picker.window.input.click("people-credit-0-remove");
    picker.window.input.click("people-credit-1-remove");
    first.send_blocking(()).unwrap();
    second.send_blocking(()).unwrap();
    picker.window.app.settle().unwrap();

    let left =
        picker.window.app.cx.read(|cx| view.read(cx).unwrap().form.edit().album_person_assignments);
    assert_eq!(left, [picked("Tomas Brell")]);
    assert_eq!(picker.closes.get(), 0, "removing a credit keeps the dropdown open");
    assert!(!picker.shows("Juno Vale"));
    picker.finish();
}
