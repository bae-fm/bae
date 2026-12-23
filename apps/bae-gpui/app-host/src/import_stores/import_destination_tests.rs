use std::{cell::RefCell, rc::Rc};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    strings::Strings,
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeImportDestination,
};
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_release_editing::GpuiImportDestination;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, AppContext, Context, Entity, FocusHandle, IntoElement, Modifiers, ParentElement, Render,
    Styled, TestAppContext, Window,
};
use serde_json::Value;

use crate::{test_strings::strings_in, FakeApp};

type Calls = Rc<RefCell<Vec<BridgeImportDestination>>>;

struct Settings {
    root: FocusHandle,
    stack: Entity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    focus: FocusHandle,
    enabled: bool,
    calls: Calls,
}

impl Render for Settings {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let calls = self.calls.clone();
        let destination = GpuiImportDestination {
            control: GpuiImportDestination::control("import-to", &self.focus, strings)
                .enabled(self.enabled),
            destination: BridgeImportDestination::ThisDevice,
            stack: self.stack.clone(),
            select: Rc::new(move |destination, _, _| calls.borrow_mut().push(*destination)),
        }
        .element(theme, strings);
        let content = div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .items_start()
            .pt_16()
            .child(destination)
            .child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

struct Stage {
    window: HarnessWindow,
    counter: ViewWorkCounter,
    calls: Calls,
    app: FakeApp,
}

impl Stage {
    async fn open(enabled: bool) -> Self {
        let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let calls = Calls::default();
        let seen = calls.clone();
        let (counter, opening) = app.cx.update(|cx| {
            focus::bind_keys(cx);
            let counter = ViewWorkCounter::install(cx);
            let opening = cx.open_window(Default::default(), move |window, cx| {
                cx.new(|cx| {
                    let theme = GpuiTheme::resolve(Default::default(), window.appearance());
                    let theme = GpuiWindowTheme::fixed(theme, cx);
                    let strings = cx.new(|_| strings_in("en-US"));
                    let root = cx.focus_handle();
                    window.focus(&root, cx);
                    let stack = cx.new(|cx| {
                        Presentations::new(
                            root.clone(),
                            theme.clone(),
                            strings.clone(),
                            true,
                            window,
                            cx,
                        )
                    });
                    let focus = cx.focus_handle();
                    Settings { root, stack, theme, strings, focus, enabled, calls: seen }
                })
            });
            (counter, opening)
        });
        app.cx.run_until_parked();
        let handle = opening.await.unwrap();
        let mut window = HarnessWindow::new(handle.into(), &app.cx);
        window.set_viewport();
        window.visual.update(|window, _| window.activate_window());
        app.settle().unwrap();
        counter.take();
        Self { window, counter, calls, app }
    }

    /// Run `input`, which takes at most `draws` draws.
    fn input(&mut self, name: &'static str, draws: usize, input: impl FnOnce(&mut HarnessWindow)) {
        self.app.settle().unwrap();
        self.counter.take();
        input(&mut self.window);
        self.app.settle().unwrap();
        WorkBudget::discrete(name)
            .allow_draws(draws, "the press, the release, and a menu that opens")
            .check(&self.counter.take())
            .unwrap();
    }

    /// The accessibility nodes of `role`, in no order.
    fn nodes(&mut self, role: &str) -> Vec<Value> {
        self.window.activate_accessibility();
        self.app.settle().unwrap();
        let tree = self.window.tree();
        let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
        nodes.values().filter(|node| node["aria"]["role"] == role).cloned().collect()
    }

    fn close(mut self) {
        self.window.visual.update(|window, _| window.remove_window());
        self.app.finish();
    }
}

#[gpui::test]
async fn choosing_a_destination_sends_it_once(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(true).await;
    let button = stage.nodes("ComboBox");
    assert_eq!(button.len(), 1);
    assert_eq!(button[0]["aria"]["label"], "Import to");
    assert_eq!(button[0]["aria"]["value"], "This computer");

    stage.input("Open the destinations", 3, |window| window.click("import-to"));
    let mut choices: Vec<_> = stage
        .nodes("MenuItemRadio")
        .iter()
        .map(|node| (node["aria"]["label"].to_string(), node["aria"]["toggled"].to_string()))
        .collect();
    choices.sort();
    assert_eq!(
        choices,
        [
            ("\"Cloud\"".to_owned(), "\"False\"".to_owned()),
            ("\"This computer\"".to_owned(), "\"True\"".to_owned()),
        ]
    );
    let painted = stage.window.painted_texts();
    let words: Vec<_> = painted.iter().map(|(words, _)| words.as_str()).collect();
    assert_eq!(words, ["This computer", "This computer", "Cloud"]);
    let cloud = painted[2].1.center();

    stage.input("Choose Cloud", 3, |window| window.visual.simulate_click(cloud, Modifiers::none()));
    assert_eq!(stage.calls.take(), [BridgeImportDestination::Cloud]);
    stage.close();
}

#[gpui::test]
async fn a_disabled_destination_opens_no_menu(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(false).await;
    stage.input("Press a disabled destination", 2, |window| window.click("import-to"));
    assert!(stage.nodes("MenuItemRadio").is_empty());
    assert!(stage.calls.take().is_empty());
    stage.close();
}
