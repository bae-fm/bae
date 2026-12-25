//! The ⓘ beside each catalog's switch, what its popover says and the pages its links open.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::theme::{GpuiThemeTextStyle, GpuiWindowTheme};
use bae_gpui_bae_kit_services::{ConfigStore, LibrarySessionHandle, PreparedLibrary};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{
    focus, shaped_width, view_work_counter::ViewWorkCounter, Presentations,
};
use bae_gpui_components::ErrorAlert;
use bae_gpui_fake_core::{fake_config, FakeAppHandle, FakeBridgeHost};
use bae_gpui_fixtures::settings::import as fixture;
use bae_gpui_services::{
    app_error_alert::AppErrorAlert, desktop_services::DesktopServices, ui_store::UiStore,
    web_links::OpenPage,
};
use bae_gpui_settings_window::{GpuiSettingsImport, ImportPaneCalls, SettingsPaneParts};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, point, px, AppContext, Bounds, Context, Entity, FocusHandle, IntoElement, Modifiers,
    ParentElement, Pixels, Point, Render, Styled, Task, TestAppContext, Window,
};

use super::mac_settings_import_tests::open_import;
use crate::{stage::theme, test_strings::strings_in, FakeApp};

#[gpui::test]
async fn pressing_the_musicbrainz_info_tip_shows_its_paragraphs(_cx: &mut TestAppContext) {
    let mut settings = open_import(fixture::synced_library()).await;

    let budget = WorkBudget::discrete("pressing_the_musicbrainz_info_tip_shows_its_paragraphs");
    settings.interaction(budget, |window| window.click("settings-about-musicbrainz"));
    settings.node("Link", "MusicBrainz");
    let texts = settings.texts();
    assert!(texts.contains(&"You need no account or key.".to_string()), "{texts:?}");
    settings.finish();
}

#[gpui::test]
async fn pressing_the_discogs_info_tip_shows_its_links(_cx: &mut TestAppContext) {
    let mut settings = open_import(fixture::synced_library()).await;

    let budget = WorkBudget::discrete("pressing_the_discogs_info_tip_shows_its_links");
    settings.interaction(budget, |window| window.click("settings-about-discogs"));
    settings.node("Link", "Discogs");
    settings.node("Link", "get your free API key");
    settings.finish();
}

/// The Import pane in a window of its own, with what its links ask to open.
struct PaneWindow {
    app: FakeApp,
    window: HarnessWindow,
    handle: Arc<FakeAppHandle>,
    opened: Rc<RefCell<Vec<String>>>,
}

struct PaneRoot {
    focus: FocusHandle,
    pane: Entity<GpuiSettingsImport<FakeAppHandle>>,
    presentations: Entity<Presentations>,
    _error_alert: Entity<ErrorAlert>,
}

impl Render for PaneRoot {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let root = div().size_full().child(self.pane.clone()).child(self.presentations.clone());
        ViewWorkCounter::root(focus::window_root(root, &self.focus), cx)
    }
}

impl PaneRoot {
    fn new(
        language: &str,
        handle: Arc<FakeAppHandle>,
        unanswered: UnansweredCount,
        open_page: OpenPage,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        let strings = strings_in(language).into_entity(cx);
        let theme = GpuiWindowTheme::fixed(theme(), cx);
        let presentations = cx.new(|cx| {
            Presentations::new(focus.clone(), theme.clone(), strings.clone(), true, window, cx)
        });
        let alert = cx.new(AppErrorAlert::new);
        let error_alert = cx.new(|cx| {
            ErrorAlert::new(alert.clone(), presentations.clone(), strings.clone(), window, cx)
        });
        let ui = cx.new(|cx| UiStore::new(alert, cx));
        let seed = fixture::synced_library().seed.expect("the fixture has a seed");
        let parts = SettingsPaneParts::new(
            strings,
            theme,
            presentations.clone(),
            cx.new(|_| fake_config("library-1")),
            unanswered,
            ui,
            Rc::new(|operation, error, _| panic!("{operation}: {error}")),
        );
        let store =
            ConfigStore::new(fake_config("library-1"), seed.saving, seed.recorded_storage, cx);
        let calls = ImportPaneCalls::new(handle.importer(), handle.settings(), open_page);
        let pane = cx.new(|cx| GpuiSettingsImport::new(parts, store, calls, window, cx));
        window.focus(&focus, cx);
        Self { focus, pane, presentations, _error_alert: error_alert }
    }
}

impl PaneWindow {
    async fn open() -> Self {
        Self::open_in("en-US").await
    }

    /// [`Self::open`] with the pane in `language`.
    async fn open_in(language: &'static str) -> Self {
        let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let library = Arc::new(fixture::synced_library());
        let handle = app.host.prepared(library).open(false).expect("the library opens");
        let unanswered = UnansweredCount::default();
        let awaited = unanswered.clone();
        app.also_await(move |_| awaited.value());
        let opened = Rc::new(RefCell::new(Vec::new()));
        let asked = opened.clone();
        let open_page: OpenPage = Rc::new(move |url, _, _| {
            asked.borrow_mut().push(url.to_string());
            Task::ready(Ok(()))
        });
        let session = handle.clone();
        let opening = app.cx.update(|cx| {
            cx.open_window(Default::default(), |window, cx| {
                cx.new(|cx| PaneRoot::new(language, session, unanswered, open_page, window, cx))
            })
        });
        app.cx.run_until_parked();
        let root = opening.await.expect("the test window opened");
        let mut window = HarnessWindow::new(root.into(), &app.cx);
        window.set_viewport();
        app.settle().expect("the pane reads");
        Self { app, window, handle, opened }
    }

    /// Clicks where the words of the link `name` are painted.
    fn click_link(&mut self, name: &str) {
        let painted = self.window.painted_semantics();
        let (_, bounds) = painted
            .into_iter()
            .find(|(semantics, _)| semantics.label.as_deref() == Some(name))
            .unwrap_or_else(|| panic!("The window paints no link {name}"));
        self.click_on_link("clicking_a_link_opens_its_page", bounds.center());
    }

    /// Clicks a link at `place`, as the interaction `name`.
    fn click_on_link(&mut self, name: &'static str, place: Point<Pixels>) {
        let window = &mut self.window;
        let budget = WorkBudget::discrete(name)
            .allow_draws(3, "the press and release, then the link underlines under the pointer");
        self.app.counted(budget, |_| window.visual.simulate_click(place, Modifiers::default()));
    }

    fn finish(mut self) {
        self.window.visual.update(|window, _| window.remove_window());
        self.app.cx.run_until_parked();
        self.handle.close_library(None).expect("the library closes");
        self.app.finish();
    }
}

#[gpui::test]
async fn clicking_a_link_opens_its_page(_cx: &mut TestAppContext) {
    let mut pane = PaneWindow::open().await;
    pane.window.click("settings-about-discogs");
    pane.app.settle().expect("the popover opens");

    pane.click_link("get your free API key");
    assert_eq!(*pane.opened.borrow(), ["https://www.discogs.com/settings/developers"]);
    pane.finish();
}

#[gpui::test]
async fn clicking_the_first_letter_of_a_wrapped_links_row_opens_its_page(_cx: &mut TestAppContext) {
    // The French words of the link wrap onto the paragraph's second row.
    let mut pane = PaneWindow::open_in("fr").await;
    pane.window.click("settings-about-discogs");
    pane.app.settle().expect("the popover opens");

    let (_, paragraph) = pane
        .window
        .painted_texts()
        .into_iter()
        .find(|(words, _)| words.starts_with("Pour vous connecter"))
        .expect("the popover paints the paragraph with the key's link");
    let line = GpuiThemeTextStyle::BODY.line_height.expect("the body has a line height");
    let first_letter = point(paragraph.left() + px(2.), paragraph.top() + line * 1.5);
    pane.click_on_link(
        "clicking_the_first_letter_of_a_wrapped_links_row_opens_its_page",
        first_letter,
    );
    assert_eq!(*pane.opened.borrow(), ["https://www.discogs.com/settings/developers"]);
    pane.finish();
}

/// Checks that the boxes of the key's link in the popover about Discogs in `language` are as wide
/// together as `words`, and that a click in each opens its page.
async fn check_key_link_boxes(language: &'static str, words: &'static str) {
    let mut pane = PaneWindow::open_in(language).await;
    pane.window.click("settings-about-discogs");
    pane.app.settle().expect("the popover opens");

    let boxes: Vec<Bounds<Pixels>> =
        ["info-tip-second-link-0-0", "info-tip-second-link-0-0-part-1"]
            .into_iter()
            .filter_map(|id| pane.window.visual.debug_bounds(id))
            .collect();
    let style = GpuiThemeTextStyle::BODY;
    let (shaped, space) = pane.window.visual.update(|window, _| {
        let width =
            |text: &'static str| shaped_width(text.into(), style.font(), style.size, window);
        (width(words), width(" "))
    });
    // A link that wraps leaves out the space at which it wraps.
    let expected = shaped - space * (boxes.len() as f32 - 1.);
    let painted = boxes.iter().fold(px(0.), |sum, link| sum + link.size.width);
    assert!(
        (painted - expected).abs() < px(1.),
        "the boxes {boxes:?} are {painted:?} wide, and the words {expected:?}"
    );
    for link in &boxes {
        pane.click_on_link("clicking_a_right_to_left_link_opens_its_page", link.center());
    }
    let page = "https://www.discogs.com/settings/developers";
    assert_eq!(*pane.opened.borrow(), vec![page; boxes.len()]);
    pane.finish();
}

#[gpui::test]
async fn a_link_in_a_hebrew_paragraph_opens_from_its_words(_cx: &mut TestAppContext) {
    check_key_link_boxes("he", "קבל את מפתח ה-API החינמי שלך").await;
}

#[gpui::test]
async fn a_link_in_an_arabic_paragraph_opens_from_its_words(_cx: &mut TestAppContext) {
    check_key_link_boxes("ar", "احصل على مفتاح API المجاني").await;
}

#[gpui::test]
async fn a_screen_reader_reads_each_word_of_an_info_tip_once(_cx: &mut TestAppContext) {
    let mut pane = PaneWindow::open().await;
    pane.window.activate_accessibility();
    pane.window.click("settings-about-discogs");
    pane.app.settle().expect("the popover opens");

    let popover = pane.window.accessible_node("Group", "About Discogs");
    let read: String = pane
        .window
        .read_below(&popover)
        .into_iter()
        .map(|node| match node["aria"]["role"].as_str() {
            Some("Link") => node["aria"]["label"].clone(),
            _ => node["aria"]["value"].clone(),
        })
        .filter_map(|words| words.as_str().map(str::to_owned))
        .collect();
    let paragraphs: String = pane
        .window
        .painted_texts()
        .into_iter()
        .map(|(words, _)| words)
        .filter(|words| words.starts_with("Discogs is") || words.starts_with("To connect"))
        .collect();
    assert_eq!(read, paragraphs);
    pane.finish();
}

#[gpui::test]
async fn tab_and_space_open_a_link(_cx: &mut TestAppContext) {
    let mut pane = PaneWindow::open().await;
    pane.window.activate_accessibility();
    pane.window.click("settings-about-musicbrainz");
    pane.app.settle().expect("the popover opens");
    assert_eq!(pane.window.focused_aria()["label"], "About MusicBrainz");

    let window = &mut pane.window;
    let budget = WorkBudget::discrete("tab_and_space_open_a_link");
    pane.app.counted(budget, |_| window.shortcut("tab"));
    assert_eq!(pane.window.focused_aria()["label"], "MusicBrainz");

    let window = &mut pane.window;
    let budget = WorkBudget::discrete("tab_and_space_open_a_link");
    pane.app.counted(budget, |_| window.press_space());
    assert_eq!(*pane.opened.borrow(), ["https://musicbrainz.org/"]);
    pane.finish();
}
