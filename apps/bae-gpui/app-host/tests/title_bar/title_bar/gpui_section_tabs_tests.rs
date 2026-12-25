use bae_gpui::GpuiSectionTabs;
use bae_gpui_app_host::component_window::ComponentWindow;
use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiWindowTheme};
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    ui_store::{MainSection, UiStore},
};
use gpui::{
    div, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, Styled,
    TestAppContext, Window,
};

use crate::test_strings::strings_in;

/// The tabs alone under a window's root, which counts the window's draws.
struct TabsHost {
    tabs: Entity<GpuiSectionTabs>,
    root: FocusHandle,
}

impl Render for TabsHost {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let content = div().size_full().child(self.tabs.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

struct Tabs {
    window: ComponentWindow<TabsHost>,
    ui: Entity<UiStore>,
}

impl Tabs {
    async fn open() -> Self {
        let (send, receive) = std::sync::mpsc::channel();
        let window = ComponentWindow::open(move |window, cx| {
            let theme = GpuiTheme::resolve(Default::default(), window.appearance());
            let theme = GpuiWindowTheme::fixed(theme, cx);
            let strings = strings_in("en-US").into_entity(cx);
            let alert = cx.new(AppErrorAlert::new);
            let ui = cx.new(|cx| UiStore::new(alert, cx));
            send.send(ui.clone()).expect("the test waits for the store");
            let root = cx.focus_handle();
            window.focus(&root, cx);
            TabsHost { tabs: cx.new(|cx| GpuiSectionTabs::new(ui, theme, strings, cx)), root }
        })
        .await;
        let ui = receive.recv().expect("the window made its store");
        Self { window, ui }
    }

    fn section(&self) -> MainSection {
        self.window.app.cx.read(|cx| self.ui.read(cx).active_section())
    }

    /// Each tab's name and whether it is chosen, in the order a screen reader reads them.
    fn read(&mut self) -> Vec<(String, bool)> {
        let read = self.window.input.read_aria();
        let tabs = read.iter().filter(|aria| aria["role"] == "Tab");
        tabs.map(|aria| {
            let name = aria["label"].as_str().expect("a tab has a name").to_owned();
            (name, aria["selected"].as_bool().expect("a tab says whether it is chosen"))
        })
        .collect()
    }
}

#[gpui::test]
async fn strip_is_a_tab_group(_cx: &mut TestAppContext) {
    let mut tabs = Tabs::open().await;
    assert_eq!(tabs.section(), MainSection::Library);
    tabs.window.input("Choose Import", |window| window.click("section-tab-importing"));
    assert_eq!(tabs.section(), MainSection::Importing);
    tabs.window.finish();

    let mut tabs = Tabs::open().await;
    tabs.window.input.activate_accessibility();
    tabs.window.app.settle().unwrap();
    let read = tabs.window.input.read_aria();
    assert_eq!(read.iter().filter(|aria| aria["role"] == "TabList").count(), 1);
    assert_eq!(tabs.read(), [("Library".to_owned(), true), ("Import".to_owned(), false)]);
    tabs.window.input.screen_reader_click("Tab", "Import");
    tabs.window.app.settle().unwrap();
    assert_eq!(tabs.section(), MainSection::Importing);
    assert_eq!(tabs.read(), [("Library".to_owned(), false), ("Import".to_owned(), true)]);
    tabs.window.finish();
}

#[gpui::test]
async fn the_arrow_keys_choose_the_next_tab(_cx: &mut TestAppContext) {
    let mut tabs = Tabs::open().await;
    tabs.window.input("Choose Import", |window| window.click("section-tab-importing"));
    tabs.window.input("Move back a tab", |window| window.shortcut("left"));
    assert_eq!(tabs.section(), MainSection::Library);
    tabs.window.input("Move on a tab", |window| window.shortcut("right"));
    assert_eq!(tabs.section(), MainSection::Importing);
    tabs.window.finish();
}
