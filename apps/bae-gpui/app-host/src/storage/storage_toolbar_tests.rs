use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::{
    theme::{AccentChoice, ThemeOpacity},
    BridgeStorageFilter,
};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_components::{GpuiWindow, WindowFrame};
use bae_gpui_storage_manager::{GpuiStorageToolbar, StorageToolbarHandlers, StorageToolbarState};
use gpui::{
    div, App, AppContext, Context, Entity, IntoElement, Render, Styled, TestAppContext, Tiling,
    Window,
};
use serde_json::Value;

use super::{look, tab_stops};
use crate::{
    component_window::{dark_theme, ComponentWindow},
    test_strings::strings_in,
};

struct ToolbarHost {
    state: StorageToolbarState,
    toolbar: Entity<GpuiStorageToolbar>,
    frame: GpuiWindow,
    look: bae_gpui_storage_manager::StorageBarLook,
}

impl Render for ToolbarHost {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let toolbar = self.toolbar.update(cx, |toolbar, cx| toolbar.toolbar(window, cx));
        let frame = self.frame.titled_frame(
            WindowFrame::Client {
                maximized: false,
                tiling: Tiling::default(),
                resizable: true,
                minimizable: true,
            },
            div().flex_1(),
            toolbar,
            self.look.theme.read(cx).theme(),
            self.look.strings.read(cx),
            cx,
        );
        ViewWorkCounter::root(frame, cx)
    }
}

/// What the toolbar asked of the view that shows it, in order.
type Asked = Rc<RefCell<Vec<String>>>;

/// Handlers that answer as the view that shows the toolbar does: each records what was asked and
/// shows the toolbar the result.
fn handlers(asked: &Asked) -> Rc<StorageToolbarHandlers> {
    let (filter, search, inspector, unknown) =
        (asked.clone(), asked.clone(), asked.clone(), asked.clone());
    Rc::new(StorageToolbarHandlers {
        choose_filter: Box::new(move |chosen, window, cx| {
            filter.borrow_mut().push(format!("filter {chosen:?}"));
            show(window, cx, |filter, _, _| *filter = chosen);
        }),
        search: Box::new(move |text, window, cx| {
            search.borrow_mut().push(format!("search {text}"));
            show(window, cx, |_, search, _| *search = text);
        }),
        show_inspector: Box::new(move |shown, window, cx| {
            inspector.borrow_mut().push(format!("inspector {shown}"));
            show(window, cx, |_, _, inspector| *inspector = shown);
        }),
        unknown_segment: Box::new(move |segment, _, _| {
            unknown.borrow_mut().push(format!("unknown {segment}"))
        }),
    })
}

/// Change what the open library's toolbar acts on and show it the result.
fn show(
    window: &mut Window,
    cx: &mut App,
    change: impl FnOnce(&mut BridgeStorageFilter, &mut String, &mut bool),
) {
    let host = window.root::<ToolbarHost>().flatten().expect("the host is the window's root");
    let (toolbar, state) = host.update(cx, |host, _| {
        let StorageToolbarState::Active { filter, search, inspector } = &mut host.state else {
            panic!("A toolbar with no library asks nothing");
        };
        change(filter, search, inspector);
        (host.toolbar.clone(), host.state.clone())
    });
    toolbar.update(cx, |toolbar, cx| toolbar.show(state, window, cx));
}

fn active(filter: BridgeStorageFilter) -> StorageToolbarState {
    StorageToolbarState::Active { filter, search: String::new(), inspector: false }
}

async fn open(
    state: StorageToolbarState,
    handlers: Rc<StorageToolbarHandlers>,
) -> ComponentWindow<ToolbarHost> {
    ComponentWindow::open(move |window, cx| {
        let look = look("en-US", cx);
        ToolbarHost {
            state: state.clone(),
            toolbar: cx
                .new(|cx| GpuiStorageToolbar::new(state, handlers, look.clone(), window, cx)),
            frame: GpuiWindow::new(cx),
            look,
        }
    })
    .await
}

/// The accessibility node of the control with `role` named `label`.
fn node(tree: &Value, role: &str, label: &str) -> Value {
    let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
    let mut matching = nodes
        .values()
        .filter(|node| node["aria"]["role"] == role && node["aria"]["label"] == label);
    let node = matching.next().unwrap_or_else(|| panic!("No {role} named {label}: {tree}"));
    assert!(matching.next().is_none(), "Two {role} controls named {label}");
    node.clone()
}

#[gpui::test]
async fn unknown_segment_keeps_the_filter(_cx: &mut TestAppContext) {
    let asked = Asked::default();
    let handlers = handlers(&asked);
    let mut test = open(active(BridgeStorageFilter::Local), handlers.clone()).await;

    test.update("Choose a segment that names no filter", move |_, window, cx| {
        handlers.choose_segment("3", window, cx)
    });

    assert_eq!(*asked.borrow(), ["unknown 3"]);
    test.input.activate_accessibility();
    test.app.settle().unwrap();
    let tree = test.input.tree();
    assert_eq!(node(&tree, "RadioButton", "Local")["aria"]["toggled"], "True");
    test.finish();
}

#[gpui::test]
async fn choosing_a_segment_asks_for_its_filter_and_shows_it(_cx: &mut TestAppContext) {
    let asked = Asked::default();
    let mut test = open(active(BridgeStorageFilter::All), handlers(&asked)).await;

    test.input("Choose the Cloud segment", |input| input.click("cloud"));

    assert_eq!(*asked.borrow(), ["filter Remote"]);
    test.input.activate_accessibility();
    test.app.settle().unwrap();
    let tree = test.input.tree();
    assert_eq!(node(&tree, "RadioButton", "Cloud")["aria"]["toggled"], "True");
    assert_eq!(node(&tree, "RadioButton", "All")["aria"]["toggled"], "False");
    test.finish();
}

/// Whether the Inspector button paints the tint of a button that is on.
fn inspector_is_on(test: &mut ComponentWindow<ToolbarHost>) -> bool {
    let bounds =
        test.input.visual.debug_bounds("storage-inspector").expect("the button is painted");
    let tint = dark_theme(AccentChoice::Mint).accent().opacity(ThemeOpacity::TINT).into();
    test.input.visual.update(|window, _| {
        let bounds = bounds.scale(window.scale_factor());
        window.painted_quads().iter().any(|quad| quad.bounds == bounds && quad.background == tint)
    })
}

#[gpui::test]
async fn the_inspector_button_asks_to_show_the_inspector_and_turns_on(_cx: &mut TestAppContext) {
    let asked = Asked::default();
    let mut test = open(active(BridgeStorageFilter::All), handlers(&asked)).await;
    assert!(!inspector_is_on(&mut test));

    test.input("Show the inspector", |input| input.click("storage-inspector"));

    assert_eq!(*asked.borrow(), ["inspector true"]);
    assert!(inspector_is_on(&mut test));
    test.finish();
}

#[gpui::test]
async fn the_inspector_button_asks_to_hide_the_inspector_and_turns_off(_cx: &mut TestAppContext) {
    let asked = Asked::default();
    let state = StorageToolbarState::Active {
        filter: BridgeStorageFilter::All,
        search: String::new(),
        inspector: true,
    };
    let mut test = open(state, handlers(&asked)).await;
    assert!(inspector_is_on(&mut test));

    test.input("Hide the inspector", |input| input.click("storage-inspector"));

    assert_eq!(*asked.borrow(), ["inspector false"]);
    assert!(!inspector_is_on(&mut test));
    test.finish();
}

#[gpui::test]
async fn typing_in_the_filter_field_asks_for_the_text_and_keeps_it(_cx: &mut TestAppContext) {
    let asked = Asked::default();
    let mut test = open(active(BridgeStorageFilter::All), handlers(&asked)).await;

    test.input("Put the caret in the Filter field", |input| input.click("storage-search"));
    test.input("Type a letter", |input| input.type_text("h"));

    assert_eq!(*asked.borrow(), ["search h"]);
    test.input.activate_accessibility();
    test.app.settle().unwrap();
    let tree = test.input.tree();
    assert_eq!(node(&tree, "SearchInput", "Filter")["aria"]["value"], "h", "{tree}");
    test.finish();
}

#[gpui::test]
async fn no_library_turns_the_controls_off(_cx: &mut TestAppContext) {
    let asked = Asked::default();
    let mut test = open(StorageToolbarState::Unavailable, handlers(&asked)).await;

    test.input("Press the off Cloud segment", |input| input.click("cloud"));
    test.input("Press the off Inspector button", |input| input.click("storage-inspector"));
    test.input("Press the off Filter field", |input| input.click("storage-search"));
    test.input("Type at the off Filter field", |input| input.type_text("h"));

    assert!(asked.borrow().is_empty(), "{asked:?}");
    test.finish();
}

#[gpui::test]
async fn toolbar_controls_have_names_and_roles_in_tab_order(_cx: &mut TestAppContext) {
    let asked = Asked::default();
    let mut test = open(active(BridgeStorageFilter::All), handlers(&asked)).await;
    test.input.activate_accessibility();
    test.app.settle().unwrap();

    let tree = test.input.tree();
    node(&tree, "Heading", "Storage Manager");
    for segment in ["All", "Local", "Cloud"] {
        node(&tree, "RadioButton", segment);
    }
    node(&tree, "Button", "Inspector");
    let reached = tab_stops(&mut test, 3);
    assert_eq!(reached, ["All", "Filter", "Inspector"]);
    test.finish();
}

#[gpui::test]
async fn a_language_change_keeps_what_the_filter_field_shows(_cx: &mut TestAppContext) {
    let asked = Asked::default();
    let state = StorageToolbarState::Active {
        filter: BridgeStorageFilter::All,
        search: "harbor".into(),
        inspector: false,
    };
    let mut test = open(state, handlers(&asked)).await;

    test.update("Change the language", |view, _, cx| {
        view.look.strings.update(cx, |strings, cx| {
            *strings = strings_in("de-DE");
            cx.notify();
        })
    });

    test.input.activate_accessibility();
    test.app.settle().unwrap();
    let tree = test.input.tree();
    node(&tree, "RadioButton", "Lokal");
    assert_eq!(node(&tree, "SearchInput", "Filter")["aria"]["value"], "harbor", "{tree}");
    assert!(asked.borrow().is_empty(), "{asked:?}");
    test.finish();
}
