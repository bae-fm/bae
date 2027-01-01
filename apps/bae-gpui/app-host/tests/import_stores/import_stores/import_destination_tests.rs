use std::{cell::RefCell, rc::Rc};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    strings::Strings, theme::GpuiWindowTheme, BridgeDropboxLocation, BridgeImportDestination,
    BridgeRecordedStorage, BridgeStorageLocation, LibraryHome,
};
use bae_gpui_bae_kit_services::ConfigStore;
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_fake_core::{fake_config, fake_seed};
use bae_gpui_release_editing::GpuiImportDestination;
use gpui::{
    div, Context, Entity, FocusHandle, IntoElement, Modifiers, ParentElement, Render, Styled,
    TestAppContext, Window,
};
use serde_json::Value;

use crate::layer_window::LayerWindow;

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
            home: LibraryHome::Cloud,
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
    layers: LayerWindow<Settings>,
    calls: Calls,
}

impl Stage {
    async fn open(enabled: bool) -> Self {
        let calls = Calls::default();
        let seen = calls.clone();
        let layers = LayerWindow::open("en-US", move |parts, _, cx| Settings {
            root: parts.root,
            stack: parts.stack,
            theme: parts.theme,
            strings: parts.strings,
            focus: cx.focus_handle(),
            enabled,
            calls: seen,
        })
        .await;
        Self { layers, calls }
    }

    /// Run `input`, which takes at most `draws` draws.
    fn input(&mut self, name: &'static str, draws: usize, input: impl FnOnce(&mut HarnessWindow)) {
        self.layers.input(name, draws, "the press, the release, and a menu that opens", input);
    }

    /// The accessibility nodes of `role`, in no order.
    fn nodes(&mut self, role: &str) -> Vec<Value> {
        self.layers.component.input.activate_accessibility();
        self.layers.component.app.settle().unwrap();
        let tree = self.layers.component.input.tree();
        let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
        nodes.values().filter(|node| node["aria"]["role"] == role).cloned().collect()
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
    let painted = stage.layers.component.input.painted_texts();
    let words: Vec<_> = painted.iter().map(|(words, _)| words.as_str()).collect();
    assert_eq!(words, ["This computer", "This computer", "Cloud"]);
    let cloud = painted[2].1.center();

    stage.input("Choose Cloud", 3, |window| window.visual.simulate_click(cloud, Modifiers::none()));
    assert_eq!(stage.calls.take(), [BridgeImportDestination::Cloud]);
    stage.layers.close();
}

#[gpui::test]
async fn a_disabled_destination_opens_no_menu(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(false).await;
    stage.input("Press a disabled destination", 2, |window| window.click("import-to"));
    assert!(stage.nodes("MenuItemRadio").is_empty());
    assert!(stage.calls.take().is_empty());
    stage.layers.close();
}

/// The person chooses where an import goes, except on the computer that keeps the library, which
/// has one place for it.
#[gpui::test]
fn an_import_stays_on_the_keeping_computer(cx: &mut TestAppContext) {
    let chooses = |location: Option<BridgeStorageLocation>, cx: &mut TestAppContext| {
        cx.update(|cx| {
            let recorded = BridgeRecordedStorage { location, access: None };
            let store = ConfigStore::new(fake_config("import"), fake_seed().saving, recorded, cx);
            store.chooses_import_destination(cx)
        })
    };
    let dropbox = BridgeStorageLocation::Dropbox {
        location: BridgeDropboxLocation::AppFolder,
        account_label: None,
        folder_label: None,
    };
    let kept = |computer: Option<&str>| {
        let computer = computer.map(Into::into);
        Some(BridgeStorageLocation::OwnComputer { computer })
    };
    assert!(chooses(Some(dropbox), cx));
    assert!(chooses(kept(Some("Ana’s Mac")), cx));
    assert!(!chooses(kept(None), cx));
    assert!(!chooses(None, cx));
}
