use std::sync::Arc;

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    theme::GpuiWindowTheme, BridgeAlbumHead, BridgeAlbumRating, BridgeError, BridgePersonHead,
    BridgePersonSectionKind,
};
use bae_gpui_bae_kit_services::LibrarySessionHandle;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::FakeLibrary;
use bae_gpui_library_kit::PersonSeeAll;
use bae_gpui_page_heading::GpuiLibraryBack;
use bae_gpui_services::ui_store::LibraryBrowserMode;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, px, size, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled,
    TestAppContext, Window,
};

use super::{album, Browse};
use crate::{notices_rows_steps::theme, test_strings::english};

const PERSON_READ: &str = "subscribe_person_head.set_id";

struct Root(Entity<GpuiLibraryBack>);

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(div().size_full().child(self.0.clone()), cx)
    }
}

/// The Back button, in a window over an open library's browse session.
struct Shown {
    window: HarnessWindow,
    browse: Browse,
    work: ViewWorkCounter,
}

impl Shown {
    fn open(browse: Browse, cx: &mut TestAppContext) -> Self {
        let work = cx.update(ViewWorkCounter::install);
        let library = browse.library.clone();
        let session = browse.session().clone();
        let ui = browse.ui.clone();
        let count = browse.count.clone();
        let reports = browse.reports.clone();
        cx.update(|cx| cx.set_reduce_motion(true));
        let handle = cx.add_window(move |_, cx| {
            let window_theme = GpuiWindowTheme::fixed(theme(), cx);
            let strings = cx.new(|_| english());
            Root(cx.new(|cx| {
                GpuiLibraryBack::new(
                    &library,
                    session,
                    ui,
                    strings,
                    window_theme,
                    count,
                    move |operation, _: &BridgeError, _: &mut App| {
                        reports.borrow_mut().push(operation)
                    },
                    |operation, error: &BridgeError| panic!("{operation}: {error}"),
                    cx,
                )
            }))
        });
        let mut window = HarnessWindow::new(handle.into(), cx);
        window.set_viewport();
        window.visual.run_until_parked();
        Self { window, browse, work }
    }

    fn settle(&mut self, cx: &TestAppContext) {
        self.browse.settle(cx);
        self.window.visual.run_until_parked();
    }

    /// The name a screen reader hears for Back, or `None` while nothing is drawn.
    fn name(&mut self) -> Option<String> {
        self.window.activate_accessibility();
        let tree = self.window.tree();
        let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
        let mut buttons = nodes.values().filter(|node| node["aria"]["role"] == "Button");
        let name = buttons
            .next()
            .map(|node| node["aria"]["label"].as_str().expect("Back has a name").to_owned());
        assert!(buttons.next().is_none(), "The window shows more than one button: {tree}");
        name
    }

    fn press(&mut self, cx: &TestAppContext) {
        self.window.click("library-back");
        self.settle(cx);
    }

    fn close(mut self) {
        self.window.visual.update(|window, _| window.remove_window());
    }
}

fn open_person(browse: &Browse, person_id: &str, cx: &mut TestAppContext) {
    browse.ui.update(cx, |ui, cx| ui.open_person(person_id.into(), cx));
}

fn named_people(fake: &mut FakeLibrary) {
    let fixtures = Arc::get_mut(&mut fake.people).expect("nothing else has the fixtures yet");
    for id in ["artist-1", "artist-2", "artist-3"] {
        let head = BridgePersonHead {
            person_id: id.into(),
            name: format!("Name of {id}"),
            picture: None,
            also_known_as: None,
            linked: Vec::new(),
            unlinked: Vec::new(),
        };
        fixtures.head.set(id.into(), vec![Ok(Some(head))]);
    }
}

#[gpui::test]
fn back_beside_a_list_names_the_view_and_reads_nothing(cx: &mut TestAppContext) {
    let browse = Browse::new(&[], cx);
    browse.ui.update(cx, |ui, cx| {
        ui.set_library_browser_mode(LibraryBrowserMode::Artists, cx);
    });
    browse.session().update(cx, |session, cx| session.select_artist("artist-1".into(), cx));
    let mut shown = Shown::open(browse, cx);
    assert_eq!(shown.browse.calls(PERSON_READ), Vec::<String>::new());
    shown.work.take();
    shown.press(cx);
    WorkBudget::discrete("library-back").check(&shown.work.take()).unwrap();
    assert!(shown
        .browse
        .session()
        .read_with(cx, |session, _| session.selected_artist_id().is_none()));
    assert_eq!(shown.name(), None);
    shown.close();
}

#[gpui::test]
fn back_to_a_persons_page_from_a_section_reads_the_persons_name(cx: &mut TestAppContext) {
    let browse = Browse::configured(&[], named_people, cx);
    open_person(&browse, "artist-1", cx);
    browse.session().update(cx, |session, cx| {
        let see_all =
            PersonSeeAll { person_id: "artist-1".into(), section: BridgePersonSectionKind::Albums };
        session.open_see_all(see_all, cx);
    });
    let mut shown = Shown::open(browse, cx);
    shown.settle(cx);
    assert_eq!(shown.name().as_deref(), Some("Back to Name of artist-1"));
    assert_eq!(shown.browse.calls(PERSON_READ), ["\"artist-1\""]);
    shown.close();
}

#[gpui::test]
fn back_over_a_page_moves_one_read_from_page_to_page(cx: &mut TestAppContext) {
    let browse = Browse::configured(&[], named_people, cx);
    open_person(&browse, "artist-1", cx);
    open_person(&browse, "artist-2", cx);
    let mut shown = Shown::open(browse, cx);
    shown.settle(cx);
    assert_eq!(shown.browse.calls(PERSON_READ), ["\"artist-1\""]);

    shown.window.resize(size(px(700.), px(500.)));
    shown.settle(cx);
    open_person(&shown.browse, "artist-3", cx);
    shown.settle(cx);
    assert_eq!(shown.browse.calls(PERSON_READ), ["\"artist-1\"", "\"artist-2\""]);
    assert_eq!(shown.browse.line.snapshot().open_reads.len(), 1);

    shown.work.take();
    shown.press(cx);
    WorkBudget::discrete("library-back")
        .allow_draws(3, "The retargeted read answers with the name after the press and release")
        .check(&shown.work.take())
        .unwrap();
    assert_eq!(shown.name().as_deref(), Some("Back to Name of artist-1"));
    shown.close();
}

#[gpui::test]
fn back_over_an_album_names_it_once_read(cx: &mut TestAppContext) {
    let browse = Browse::new(&[], cx);
    browse.ui.update(cx, |ui, cx| ui.select_album(Some("album-1".into()), cx));
    open_person(&browse, "artist-1", cx);
    let mut shown = Shown::open(browse, cx);
    let head = BridgeAlbumHead { album: album("album-1").album, rating: BridgeAlbumRating::Hidden };
    shown.browse.handle.album_page_reads().answer_head("album-1".into(), Some(head));
    shown.settle(cx);
    assert_eq!(shown.name().as_deref(), Some("Back to Title of album-1"));
    shown.close();
}

#[gpui::test]
fn a_failed_title_read_is_reported_and_back_still_goes_back(cx: &mut TestAppContext) {
    let browse = Browse::new(&[], cx);
    browse.ui.update(cx, |ui, cx| ui.open_work("work-1".into(), cx));
    open_person(&browse, "artist-1", cx);
    let mut shown = Shown::open(browse, cx);
    assert_eq!(shown.browse.reports.take(), ["Read the Back button's title"]);
    assert_eq!(shown.name().as_deref(), Some("Back"));
    shown.work.take();
    shown.press(cx);
    WorkBudget::discrete("library-back").check(&shown.work.take()).unwrap();
    assert_eq!(shown.browse.ui.read_with(cx, |ui, _| ui.library_pages().len()), 1);
    shown.close();
}
