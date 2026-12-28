use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::{
    theme::{AccentChoice, GpuiWindowTheme},
    BridgeArtworkImageNumber, BridgeSearchQuery, BridgeTextSignal,
};
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter};
use bae_gpui_release_editing::ImportSearchFormView;
use bae_gpui_services::{
    candidate_pane_state::{CandidatePaneState, CandidateSearchState},
    signals::Signals,
};
use gpui::{
    div, px, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, Styled,
    TestAppContext, Window,
};

use crate::{
    component_window::{dark_theme, ComponentWindow},
    test_strings::english,
};

pub(super) struct FormWindow {
    root: FocusHandle,
    pane: Entity<CandidatePaneState>,
    form: Option<Entity<ImportSearchFormView>>,
    searches: Rc<RefCell<Vec<BridgeSearchQuery>>>,
}

impl Render for FormWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(
            focus::window_root(div().w(px(420.)), &self.root).children(self.form.clone()),
            cx,
        )
    }
}

fn scanned(free_text: &str) -> Signals {
    let free_text = vec![free_text.to_owned()];
    Signals { text: BridgeTextSignal::Scanning { catalogs: Vec::new(), free_text } }
}

/// What the tests do with the search form's window.
pub(super) trait FormTests {
    /// A form over an empty candidate, with the folder's first free text read.
    async fn with_form() -> Self;
    fn form(&self) -> Entity<ImportSearchFormView>;
    fn signals(&mut self, signals: Option<Signals>);
    fn search_manually(&mut self, label: &'static str);
    fn blur(&mut self);
    fn kept(&self) -> CandidateSearchState;
    fn searches(&self) -> Vec<BridgeSearchQuery>;
    fn says_it_is_reading(&mut self) -> bool;
}

impl FormTests for ComponentWindow<FormWindow> {
    async fn with_form() -> Self {
        let mut fixture = Self::open(|window, cx| {
            let root = cx.focus_handle();
            root.focus(window, cx);
            let pane = cx.new(|_| CandidatePaneState::default());
            let searches = Rc::new(RefCell::new(Vec::new()));
            let sent = searches.clone();
            let strings = english().into_entity(cx);
            let theme = GpuiWindowTheme::fixed(dark_theme(AccentChoice::Mint), cx);
            let kept = pane.clone();
            let form = cx.new(|cx| {
                ImportSearchFormView::new(
                    kept,
                    strings,
                    theme,
                    move |query, _, _| sent.borrow_mut().push(query),
                    window,
                    cx,
                )
            });
            FormWindow { root, pane, form: Some(form), searches }
        })
        .await;
        fixture.signals(Some(scanned("Copper Sky")));
        fixture
    }

    fn form(&self) -> Entity<ImportSearchFormView> {
        self.app.cx.read(|cx| self.window.read(cx).unwrap().form.clone().expect("the form shows"))
    }

    fn signals(&mut self, signals: Option<Signals>) {
        let form = self.form();
        self.update("Read the folder's text", move |_, _, cx| {
            form.update(cx, |form, cx| form.set_signals(signals, cx));
        });
    }

    fn search_manually(&mut self, label: &'static str) {
        let form = self.form();
        self.update(label, move |_, window, cx| {
            form.update(cx, |form, cx| form.search_manually(window, cx));
        });
    }

    fn blur(&mut self) {
        self.update("Leave the field", |view, window, cx| view.root.focus(window, cx));
    }

    fn kept(&self) -> CandidateSearchState {
        self.app.cx.read(|cx| self.window.read(cx).unwrap().pane.read(cx).search().clone())
    }

    fn searches(&self) -> Vec<BridgeSearchQuery> {
        self.app.cx.read(|cx| self.window.read(cx).unwrap().searches.borrow().clone())
    }

    fn says_it_is_reading(&mut self) -> bool {
        self.input.painted_words().join(" ").contains("Reading the artwork for suggestions…")
    }
}

#[gpui::test]
async fn a_search_from_the_form_sends_one_call_with_the_typed_words(_cx: &mut TestAppContext) {
    let mut fixture = ComponentWindow::<FormWindow>::with_form().await;
    fixture.input("Focus Artist", |window| window.click("search-artist"));
    fixture.type_keys("Type into a field", "Odile Fen");
    fixture.input("Press Return", |window| window.shortcut("enter"));
    let words = BridgeSearchQuery::General { artist: "Odile Fen".into(), album: String::new() };
    assert_eq!(fixture.searches(), std::slice::from_ref(&words));
    assert_eq!(fixture.kept().artist, "Odile Fen");

    fixture.input("Press Search", |window| window.click("search"));
    assert_eq!(fixture.searches(), [words.clone(), words]);
    fixture.finish();
}

#[gpui::test]
async fn search_is_off_while_the_open_fields_are_empty(_cx: &mut TestAppContext) {
    let mut fixture = ComponentWindow::<FormWindow>::with_form().await;
    fixture.input("Press Search", |window| window.click("search"));
    fixture.input("Open the barcode", |window| window.click("search-tab-barcode"));
    fixture.input("Focus the barcode", |window| window.click("search-barcode"));
    fixture.input("Press Return", |window| window.shortcut("enter"));
    assert!(fixture.searches().is_empty());
    fixture.finish();
}

#[gpui::test]
async fn a_suggestion_that_arrives_while_typing_keeps_the_typed_text(_cx: &mut TestAppContext) {
    let mut fixture = ComponentWindow::<FormWindow>::with_form().await;
    fixture.signals(None);
    fixture.input("Focus Album", |window| window.click("search-album"));
    fixture.type_keys("Type into a field", "Cop");
    fixture.signals(Some(scanned("Copper Sky")));
    fixture.blur();
    assert_eq!(fixture.kept().album, "Cop");
    fixture.input("Focus Album again", |window| window.click("search-album"));
    fixture.input("Move to the end", |window| window.shortcut("end"));
    fixture.type_keys("Type into a field", "p");
    fixture.blur();
    assert_eq!(fixture.kept().album, "Copper Sky");
    fixture.finish();
}

#[gpui::test]
async fn search_manually_starts_artist_with_the_folders_first_text(_cx: &mut TestAppContext) {
    let mut fixture = ComponentWindow::<FormWindow>::with_form().await;
    fixture.search_manually("Search manually");
    assert_eq!(fixture.kept().artist, "Copper Sky");
    fixture.finish();
}

#[gpui::test]
async fn what_was_typed_is_kept_when_the_form_goes(_cx: &mut TestAppContext) {
    let mut fixture = ComponentWindow::<FormWindow>::with_form().await;
    fixture.input("Focus Artist", |window| window.click("search-artist"));
    fixture.type_keys("Type into a field", "Od");
    fixture.update("Leave the search", |view, _, cx| {
        view.form = None;
        cx.notify();
    });
    assert_eq!(fixture.kept().artist, "Od");
    fixture.finish();
}

#[gpui::test]
async fn the_form_says_it_reads_the_artwork_except_for_a_barcode(_cx: &mut TestAppContext) {
    let mut fixture = ComponentWindow::<FormWindow>::with_form().await;
    assert!(fixture.says_it_is_reading());
    fixture.input("Open the barcode", |window| window.click("search-tab-barcode"));
    assert!(!fixture.says_it_is_reading());
    fixture.finish();
}

#[gpui::test]
async fn the_form_says_which_image_of_the_artwork_it_reads(_cx: &mut TestAppContext) {
    let mut fixture = ComponentWindow::<FormWindow>::with_form().await;
    let form = fixture.form();
    fixture.update("Read an image of the artwork", move |_, _, cx| {
        let image = BridgeArtworkImageNumber { position: 3, total: 9 };
        form.update(cx, |form, cx| form.set_artwork_image(Some(image), cx));
    });
    let words = fixture.input.painted_words().join(" ");
    assert!(words.contains("Reading the artwork for suggestions, 3 of 9…"), "{words}");
    fixture.finish();
}

#[gpui::test]
async fn the_form_names_its_controls_and_tabs_through_them_in_order(_cx: &mut TestAppContext) {
    let mut fixture = ComponentWindow::<FormWindow>::with_form().await;
    fixture.input("Focus Artist", |window| window.click("search-artist"));
    fixture.type_keys("Type into a field", "O");
    fixture.blur();

    fixture.input.activate_accessibility();
    for label in ["General", "Catalog #", "Barcode"] {
        fixture.input.accessible_node("RadioButton", label);
    }
    for (role, label) in [
        ("RadioButton", "General"),
        ("TextInput", "Artist"),
        ("TextInput", "Album"),
        ("Button", "Search"),
    ] {
        fixture.input.shortcut("tab");
        let node = fixture.input.focused_aria();
        assert_eq!((node["role"].as_str(), node["label"].as_str()), (Some(role), Some(label)));
    }
    fixture.finish();
}
