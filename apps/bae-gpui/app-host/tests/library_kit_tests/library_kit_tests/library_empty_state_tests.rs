use std::{cell::Cell, rc::Rc};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{theme::GpuiWindowTheme, BridgeConfig};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::fake_config;
use bae_gpui_library_kit::LibraryEmptyState;
use bae_gpui_services::ui_store::LibraryBrowserMode;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, TestAppContext,
    Window,
};

use super::Browse;
use crate::{stage::theme, test_strings::english};

struct Root(Entity<LibraryEmptyState>);

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(div().size_full().child(self.0.clone()), cx)
    }
}

/// The empty view of one browser mode, in a window over an open library's browse session.
struct Shown {
    window: HarnessWindow,
    browse: Browse,
    config: Entity<BridgeConfig>,
    work: ViewWorkCounter,
    key_settings_opened: Rc<Cell<usize>>,
}

impl Shown {
    fn open(mode: LibraryBrowserMode, browse: Browse, cx: &mut TestAppContext) -> Self {
        let work = cx.update(ViewWorkCounter::install);
        let config = cx.new(|_| fake_config("library-1"));
        let key_settings_opened = Rc::new(Cell::new(0));
        let opened = key_settings_opened.clone();
        let session = browse.session().clone();
        let ui = browse.ui.clone();
        let shown = config.clone();
        cx.update(|cx| cx.set_reduce_motion(true));
        let handle = cx.add_window(move |_, cx| {
            let window_theme = GpuiWindowTheme::fixed(theme(), cx);
            let strings = english().into_entity(cx);
            Root(cx.new(|cx| {
                LibraryEmptyState::new(
                    mode,
                    session,
                    ui,
                    shown,
                    strings,
                    window_theme,
                    move |_, _| opened.set(opened.get() + 1),
                    cx,
                )
            }))
        });
        let mut window = HarnessWindow::new(handle.into(), cx);
        window.set_viewport();
        window.visual.run_until_parked();
        Self { window, browse, config, work, key_settings_opened }
    }

    fn press(&mut self, id: &'static str, cx: &TestAppContext) {
        self.work.take();
        self.window.click(id);
        self.browse.settle(cx);
        WorkBudget::discrete(id).check(&self.work.take()).unwrap();
    }

    fn close(mut self) {
        self.window.visual.update(|window, _| window.remove_window());
    }
}

/// The browse session of a library that holds `albums`, once it counted them.
fn counted(albums: &[&str], cx: &mut TestAppContext) -> Browse {
    let browse = Browse::new(albums, cx);
    browse.session().update(cx, |session, cx| session.start(cx));
    browse.settle(cx);
    browse
}

/// The albums mode's empty view of a library with no albums, once it was counted.
fn nothing_imported(cx: &mut TestAppContext) -> Shown {
    let browse = counted(&[], cx);
    Shown::open(LibraryBrowserMode::Albums, browse, cx)
}

#[gpui::test]
fn empty_library_offers_import_and_a_discogs_key(cx: &mut TestAppContext) {
    let mut shown = nothing_imported(cx);
    assert_eq!(
        shown.window.painted_words(),
        ["No albums", "Import some music to get started", "Import folder…", "Add Discogs key…"],
    );
    shown.close();
}

#[gpui::test]
fn a_screen_reader_reads_the_empty_librarys_title_and_description(cx: &mut TestAppContext) {
    let mut shown = nothing_imported(cx);
    shown.window.activate_accessibility();
    shown.window.visual.run_until_parked();
    let read = shown.window.read_aria();
    let labels: Vec<_> = read.iter().filter(|aria| aria["role"] == "Label").collect();
    let texts: Vec<_> = labels.iter().map(|aria| aria["value"].as_str()).collect();
    assert_eq!(texts, [Some("No albums"), Some("Import some music to get started")], "{read:?}");
    shown.close();
}

#[gpui::test]
fn import_folder_presents_the_folder_picker(cx: &mut TestAppContext) {
    let mut shown = nothing_imported(cx);
    shown.press("import-folder", cx);
    assert!(shown.browse.ui.read_with(cx, |ui, _| ui.is_import_folder_picker_presented()));
    shown.close();
}

#[gpui::test]
fn add_discogs_key_opens_the_key_settings(cx: &mut TestAppContext) {
    let mut shown = nothing_imported(cx);
    shown.press("add-discogs-key", cx);
    assert_eq!(shown.key_settings_opened.get(), 1);
    shown.close();
}

#[gpui::test]
fn a_usable_discogs_takes_the_key_button_away(cx: &mut TestAppContext) {
    let mut shown = nothing_imported(cx);
    shown.config.update(cx, |config, cx| {
        config.discogs_key_needed = false;
        cx.notify();
    });
    shown.window.visual.run_until_parked();
    assert_eq!(
        shown.window.painted_words(),
        ["No albums", "Import some music to get started", "Import folder…"],
    );
    shown.close();
}

#[gpui::test]
fn populated_library_says_only_what_is_not_credited(cx: &mut TestAppContext) {
    let browse = counted(&["a"], cx);
    let mut shown = Shown::open(LibraryBrowserMode::Composers, browse, cx);
    assert_eq!(shown.window.painted_words(), ["No composer credits in your library"]);
    shown.close();
}

#[gpui::test]
fn a_config_change_draws_nothing_without_buttons(cx: &mut TestAppContext) {
    let browse = counted(&["a"], cx);
    let shown = Shown::open(LibraryBrowserMode::Composers, browse, cx);
    shown.work.take();
    shown.config.update(cx, |config, cx| {
        config.discogs_key_needed = false;
        cx.notify();
    });
    cx.run_until_parked();
    WorkBudget::discrete("Change the config under a title alone")
        .allow_draws(0, "The title alone reads no config")
        .check(&shown.work.take())
        .unwrap();
    shown.close();
}

#[gpui::test]
fn uncounted_library_shows_the_title_alone(cx: &mut TestAppContext) {
    let browse = Browse::new(&[], cx);
    let mut shown = Shown::open(LibraryBrowserMode::Artists, browse, cx);
    assert_eq!(shown.window.painted_words(), ["No artists"]);

    shown.browse.session().update(cx, |session, cx| session.start(cx));
    shown.browse.settle(cx);
    shown.window.visual.run_until_parked();
    assert_eq!(
        shown.window.painted_words(),
        ["No artists", "Import some music to get started", "Import folder…", "Add Discogs key…"],
    );
    shown.close();
}
