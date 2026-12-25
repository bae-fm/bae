use std::{cell::Cell, rc::Rc};

use bae_gpui_app_host::screen_reader::screen_reader_opens_and_closes;
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    strings::{LocalePreferences, MessageBugs, Strings},
    text_direction::TextDirection,
    theme::{GpuiTheme, ThemeSize, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::{Control, OnReturn},
    focus,
    view_work_counter::ViewWorkCounter,
    GpuiItem, Pasteboard,
};
use bae_gpui_components::{
    GpuiBox, GpuiCopyText, GpuiDisclosure, GpuiFact, GpuiFactsGrid, LineCut, SelectableText,
};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, px, size, AppContext, ClipboardItem, Context, FocusHandle, InteractiveElement,
    IntoElement, Modifiers, ParentElement, Render, Styled, TestAppContext, TextOverflow, Window,
    WindowAppearance, WindowHandle,
};

use crate::FakeApp;

const ADDRESS: &str = "http://192.168.1.20:4533";
const FILE_NAME: &str = "01 Example Track… From the original import folder disc 2.flac";

#[test]
fn file_name_is_cut_in_the_middle() {
    assert_eq!(LineCut::FileName.overflow(), TextOverflow::TruncateMiddle("…".into()));
}

#[test]
fn title_is_cut_at_the_end() {
    assert_eq!(LineCut::Prose.overflow(), TextOverflow::Truncate("…".into()));
}

struct SectionsFixture {
    root: FocusHandle,
    disclosure: FocusHandle,
    group: FocusHandle,
    child: FocusHandle,
    expanded: bool,
    copy: FocusHandle,
    writes: Rc<Cell<usize>>,
    strings: Strings,
}

impl Render for SectionsFixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
        let direction = TextDirection::LeftToRight;
        let empty = GpuiBox { rows: vec![], empty: None }
            .element(theme, &self.strings, window, cx)
            .debug_selector(|| "empty-content".into());
        let grouped = div()
            .debug_selector(|| "grouped-content".into())
            .grid()
            .grid_cols_max_content(1)
            .grid_rows_max_content(1)
            .child(div().col_start(1).row_start(1).w(px(40.)).h(px(10.)))
            .child(div().col_start(1).row_start(1).w(px(20.)).h(px(30.)));
        let item = GpuiItem::new(
            SelectableText {
                id: "item-content".into(),
                text: FILE_NAME.into(),
                cut: Some(LineCut::FileName),
                single_line: true,
                theme,
            }
            .into_any_element(),
        )
        .element(theme, direction)
        .w(px(240.))
        .debug_selector(|| "item".into());
        let facts = GpuiFactsGrid {
            facts: vec![GpuiFact {
                id: "folder-value".into(),
                label: "Folder".into(),
                value: "Library folder on the external drive beside the original disc images"
                    .into(),
                numeric: false,
            }],
            wide: false,
        }
        .element(theme, direction, cx)
        .w(px(220.));
        let child = Control::new("child", "Child", &self.child);
        let child_row = child.element(div().child("Child"), gpui::Role::Button, theme);
        let child_row = child.action(child_row, OnReturn::PassOn, |_, _| {}).into_any_element();
        let change = cx.listener(|view, expanded: &bool, _, cx| {
            view.expanded = *expanded;
            cx.notify();
        });
        let disclosure = GpuiDisclosure {
            control: Control::new("advanced", "Advanced", &self.disclosure),
            group_focus: self.group.clone(),
            label: "Advanced".into_any_element(),
            expanded: self.expanded,
            direction,
            theme,
        }
        .element(
            &self.strings,
            || vec![child_row],
            move |expanded, window, cx| change(&expanded, window, cx),
            window,
            cx,
        );
        let writes = self.writes.clone();
        let address = GpuiCopyText {
            id: "copy".into(),
            text: ADDRESS.into(),
            after: Some("(Wi-Fi)".into()),
            focus: self.copy.clone(),
        }
        .element(
            theme,
            &self.strings,
            move |text, cx| {
                Pasteboard::copy(text, cx);
                writes.set(writes.get() + 1);
            },
            cx,
        );
        let root = focus::window_root(div().flex().flex_col().items_start(), &self.root)
            .child(empty)
            .child(grouped)
            .child(item)
            .child(facts)
            .child(address)
            .child(div().w(px(260.)).child(disclosure));
        ViewWorkCounter::root(root, cx)
    }
}

async fn open(app: &FakeApp) -> (ViewWorkCounter, WindowHandle<SectionsFixture>, HarnessWindow) {
    // Counts the fixture's work apart from the app's.
    let counter = app.cx.update(ViewWorkCounter::install);
    let (window, input) = open_window(app).await;
    counter.take();
    (counter, window, input)
}

/// The fixture's window, whose work the app counts.
async fn open_window(app: &FakeApp) -> (WindowHandle<SectionsFixture>, HarnessWindow) {
    let opening = app.cx.update(|cx| {
        focus::bind_keys(cx);
        cx.open_window(Default::default(), |window, cx| {
            cx.new(|cx| {
                let root = cx.focus_handle();
                window.focus(&root, cx);
                SectionsFixture {
                    root,
                    disclosure: cx.focus_handle(),
                    group: cx.focus_handle(),
                    child: cx.focus_handle(),
                    expanded: false,
                    copy: cx.focus_handle(),
                    writes: Rc::new(Cell::new(0)),
                    strings: Strings::new(
                        LocalePreferences { languages: vec!["en".into()], ..Default::default() }
                            .resolve(),
                        MessageBugs::new(|message| panic!("{message}")),
                    ),
                }
            })
        })
    });
    app.cx.run_until_parked();
    let window = opening.await.unwrap();
    let mut input = HarnessWindow::new(window.into(), &app.cx);
    input.set_viewport();
    app.settle().unwrap();
    (window, input)
}

#[gpui::test]
async fn empty_content(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (counter, _, mut input) = open(&app).await;
    assert_eq!(input.visual.debug_bounds("empty-content").unwrap().size, size(px(0.), px(0.)));
    WorkBudget::discrete("Inspect empty content")
        .allow_draws(0, "Reading recorded bounds requests no draw")
        .check(&counter.take())
        .unwrap();
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn grouped_content(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (counter, _, mut input) = open(&app).await;
    assert_eq!(input.visual.debug_bounds("grouped-content").unwrap().size, size(px(40.), px(30.)));
    let item = input.visual.debug_bounds("item").unwrap();
    let content = input.visual.debug_bounds("item-content").unwrap();
    assert_eq!(content.left() - item.left(), ThemeSize::LEAD + ThemeSpace::RELATED);
    assert_eq!(content.right(), item.right());
    let value = input.visual.debug_bounds("folder-value").unwrap();
    assert_eq!(value.size.width, px(220. - 84.) - ThemeSpace::GROUP);
    assert!(value.size.height > px(14.));
    WorkBudget::discrete("Inspect grouped content")
        .allow_draws(0, "Reading recorded bounds requests no draw")
        .check(&counter.take())
        .unwrap();
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn copy_selection_preserves_the_full_file_name(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (counter, _, mut input) = open(&app).await;
    input.click("item-content");
    app.settle().unwrap();
    WorkBudget::discrete("Focus the file name").check(&counter.take()).unwrap();
    for (name, keys) in [("Select the full file name", "ctrl-a"), ("Copy the selection", "ctrl-c")]
    {
        input.shortcut(keys);
        app.settle().unwrap();
        WorkBudget::discrete(name).check(&counter.take()).unwrap();
    }
    assert_eq!(
        input.visual.read_from_clipboard().and_then(|item| item.text()).as_deref(),
        Some(FILE_NAME)
    );
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn disclosure_removes_children_and_restores_focus(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (counter, window, mut input) = open(&app).await;
    let calls = app.host.line.calls().len();
    let press = |name, counter: &ViewWorkCounter| {
        app.settle().unwrap();
        WorkBudget::discrete(name).check(&counter.take()).unwrap();
    };

    input.click("advanced");
    press("Open the disclosure", &counter);
    assert!(input.visual.debug_bounds("child").is_some());
    input.shortcut("tab");
    press("Focus the child", &counter);
    let child = app.cx.read(|cx| window.read(cx).unwrap().child.clone());
    input.visual.update(|window, _| assert!(child.is_focused(window)));
    app.cx.update(|cx| {
        window
            .update(cx, |view, _, cx| {
                view.expanded = false;
                cx.notify();
            })
            .unwrap();
    });
    press("Collapse while the child has focus", &counter);
    assert!(input.visual.debug_bounds("child").is_none());
    let disclosure = app.cx.read(|cx| window.read(cx).unwrap().disclosure.clone());
    input.visual.update(|window, _| assert!(disclosure.is_focused(window)));
    input.shortcut("enter");
    press("Open with Return", &counter);
    assert!(input.visual.debug_bounds("child").is_some());
    input.press_space();
    press("Close with Space", &counter);
    assert!(input.visual.debug_bounds("child").is_none());
    assert_eq!(app.host.line.calls().len(), calls);
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn disclosure_exposes_expanded_state(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (counter, _, mut input) = open(&app).await;
    input.activate_accessibility();
    app.settle().unwrap();
    WorkBudget::discrete("Activate accessibility")
        .allow_draws(1, "GPUI builds the accessibility tree on activation")
        .check(&counter.take())
        .unwrap();

    for expanded in [false, true] {
        let tree = input.tree();
        let nodes = tree["nodes"].as_object().unwrap();
        let header = nodes.values().find(|node| node["aria"]["label"] == "Advanced").unwrap();
        assert_eq!(header["aria"]["role"], "Button");
        assert_eq!(header["aria"]["expanded"], expanded);
        assert!(header["aria"]["on_action"]
            .as_array()
            .unwrap()
            .iter()
            .any(|action| action == "Click"));
        assert_eq!(nodes.values().any(|node| node["aria"]["label"] == "Child"), expanded);
        assert!(input.visual.debug_bounds("advanced").is_some());
        assert_eq!(input.visual.debug_bounds("child").is_some(), expanded);
        if !expanded {
            input.click("advanced");
            app.settle().unwrap();
            WorkBudget::discrete("Open with accessibility active").check(&counter.take()).unwrap();
        }
    }
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn copy_address_keeps_its_geometry_and_excludes_the_network_label(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (counter, window, mut input) = open(&app).await;
    let original = input.visual.debug_bounds("copy-address").unwrap();
    let button = input.visual.debug_bounds("copy").unwrap();
    assert_eq!(button.size, size(px(16.), px(16.)));
    let calls = app.host.line.calls().len();
    let previous = "Before Copy";
    input.visual.write_to_clipboard(ClipboardItem::new_string(previous.into()));

    input.visual.simulate_mouse_move(original.center(), None, Modifiers::none());
    app.settle().unwrap();
    WorkBudget::discrete("Hover over the address").check(&counter.take()).unwrap();
    assert_eq!(input.visual.debug_bounds("copy-address"), Some(original));
    assert_eq!(input.visual.debug_bounds("copy"), Some(button));
    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().writes.get()), 0);
    assert_eq!(
        input.visual.read_from_clipboard().and_then(|item| item.text()).as_deref(),
        Some(previous)
    );

    input.visual.simulate_mouse_move(button.center(), None, Modifiers::none());
    app.settle().unwrap();
    WorkBudget::discrete("Hover over Copy").check(&counter.take()).unwrap();
    assert_eq!(input.visual.debug_bounds("copy-address"), Some(original));
    assert_eq!(input.visual.debug_bounds("copy"), Some(button));
    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().writes.get()), 0);

    input.visual.simulate_mouse_move(gpui::point(px(500.), px(500.)), None, Modifiers::none());
    app.settle().unwrap();
    WorkBudget::discrete("Leave the address").check(&counter.take()).unwrap();
    input.shortcut("tab");
    app.settle().unwrap();
    WorkBudget::discrete("Focus Copy").check(&counter.take()).unwrap();
    let focus = app.cx.read(|cx| window.read(cx).unwrap().copy.clone());
    input.visual.update(|window, _| assert!(focus.is_focused(window)));
    assert_eq!(input.visual.debug_bounds("copy-address"), Some(original));
    assert_eq!(input.visual.debug_bounds("copy"), Some(button));

    input.shortcut("enter");
    app.settle().unwrap();
    WorkBudget::discrete("Activate Copy with Return").check(&counter.take()).unwrap();
    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().writes.get()), 1);
    assert_eq!(
        input.visual.read_from_clipboard().and_then(|item| item.text()).as_deref(),
        Some(ADDRESS)
    );
    assert_eq!(app.host.line.calls().len(), calls);
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn copy_button_has_an_accessible_name_before_hover(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (counter, window, mut input) = open(&app).await;
    input.activate_accessibility();
    app.settle().unwrap();
    WorkBudget::discrete("Activate accessibility")
        .allow_draws(1, "GPUI builds the accessibility tree on activation")
        .check(&counter.take())
        .unwrap();
    let address = input.visual.debug_bounds("copy-address").unwrap();
    let tree = input.tree();
    let nodes = tree["nodes"].as_object().unwrap();
    let copy = nodes.values().find(|node| node["aria"]["label"] == "Copy").unwrap();
    assert!(copy["aria"]["on_action"].as_array().unwrap().iter().any(|action| action == "Click"));
    input.click_accessible("Button", "Copy", "copy");
    app.settle().unwrap();
    WorkBudget::discrete("Click Copy with accessibility active").check(&counter.take()).unwrap();
    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().writes.get()), 1);
    assert_eq!(input.visual.debug_bounds("copy-address"), Some(address));
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn a_screen_reader_opens_and_closes_a_disclosure(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (_, mut input) = open_window(&app).await;

    screen_reader_opens_and_closes(&mut app, &mut input, "advanced");
    assert!(input.visual.debug_bounds("child").is_none(), "the closed disclosure shows no child");
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}
