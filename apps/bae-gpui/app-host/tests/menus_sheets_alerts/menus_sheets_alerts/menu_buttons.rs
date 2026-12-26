//! The buttons that open menus, each in a window of its own.

use std::rc::Rc;

use bae_gpui_app_host::screen_reader::screen_reader_opens_and_closes;
use bae_gpui_app_test_support::{reader_nodes, HarnessWindow};
use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiWindowTheme};
use bae_gpui_bae_kit_views::{
    control::Control, focus, pop_up_entries, view_work_counter::ViewWorkCounter, GpuiPopUpButton,
    MenuLines, Presentations,
};
use bae_gpui_components::{GpuiInlineMenu, GpuiMoreMenu, MoreMenuLook};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, px, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Pixels, Render,
    Styled, TestAppContext, Window,
};

use super::menus::{choose_value, option, painted_words};
use crate::{test_strings::strings_in, FakeApp};

/// Which button opens the choices.
#[derive(Clone, Copy)]
enum Chooser {
    PopUp {
        native: bool,
    },
    InlineMenu,
    /// The ⋯ menu button, turned off.
    MoreOff,
}

/// A window whose button opens its choices.
struct ChooserStage {
    root: FocusHandle,
    stack: Entity<Presentations>,
    focus: FocusHandle,
    chooser: Chooser,
}

impl Render for ChooserStage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let entries: MenuLines = Rc::new(|_| {
            let choices = vec![option("Off", 0, None), option("Only me", 1, None)];
            pop_up_entries(choices, &1, choose_value())
        });
        let stack = self.stack.clone();
        let theme = GpuiTheme::resolve(Default::default(), window.appearance());
        let button = match self.chooser {
            Chooser::PopUp { native } => GpuiPopUpButton {
                control: Control::new("share", "Share with", &self.focus),
                value: "Only me".into(),
                entries,
                native,
                width: None,
                stack,
                theme,
            }
            .into_any_element(),
            Chooser::InlineMenu => GpuiInlineMenu {
                control: Control::new("share", "Only me", &self.focus),
                action: false,
                entries,
                stack,
                theme,
            }
            .into_any_element(),
            Chooser::MoreOff => GpuiMoreMenu {
                control: Control::new("share", "More", &self.focus).enabled(false),
                look: MoreMenuLook::Plain,
                concealed: false,
                entries,
                stack,
                theme,
            }
            .into_any_element(),
        };
        let content = div()
            .size_full()
            .relative()
            .pt(px(100.))
            // Room on each side of the button, so no menu meets the window's edge.
            .px(px(300.))
            .flex()
            .flex_col()
            .items_start()
            .child(button)
            .child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

async fn open_chooser(chooser: Chooser, language: &'static str) -> (FakeApp, HarnessWindow) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let opening = app.cx.update(|cx| {
        focus::bind_keys(cx);
        cx.open_window(Default::default(), move |window, cx| {
            cx.new(|cx| {
                let theme = GpuiTheme::resolve(Default::default(), window.appearance());
                let theme = GpuiWindowTheme::fixed(theme, cx);
                let strings = strings_in(language).into_entity(cx);
                let root = cx.focus_handle();
                let stack =
                    cx.new(|cx| Presentations::new(root.clone(), theme, strings, true, window, cx));
                ChooserStage { root, stack, focus: cx.focus_handle(), chooser }
            })
        })
    });
    app.cx.run_until_parked();
    let handle = opening.await.unwrap();
    let mut window = HarnessWindow::new(handle.into(), &app.cx);
    window.set_viewport();
    app.settle().unwrap();
    (app, window)
}

fn close_chooser(app: FakeApp, mut window: HarnessWindow) {
    window.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn a_menu_button_is_a_pop_up_that_press_opens(_cx: &mut TestAppContext) {
    let (app, mut window) = open_chooser(Chooser::PopUp { native: false }, "en-US").await;
    let button = window.visual.debug_bounds("share").unwrap();
    window.click("share");
    app.settle().unwrap();
    // The chosen line stands on the button's line.
    let chosen = window.visual.debug_bounds("menu-line-1").unwrap();
    assert_eq!(chosen.center().y, button.center().y);
    window.shortcut("escape");
    app.settle().unwrap();
    assert!(window.visual.debug_bounds("menu-face-0").is_none());
    window.press_space();
    app.settle().unwrap();
    assert!(window.visual.debug_bounds("menu-face-0").is_some());
    window.shortcut("escape");
    app.settle().unwrap();
    assert!(window.visual.debug_bounds("menu-face-0").is_none());
    // A screen reader's press, which sends the window no mouse or key event.
    window.activate_accessibility();
    app.settle().unwrap();
    window.screen_reader_click("ComboBox", "Share with");
    app.settle().unwrap();
    assert!(window.visual.debug_bounds("menu-face-0").is_some());
    close_chooser(app, window);
}

#[gpui::test]
async fn a_screen_reader_opens_and_closes_a_pop_up_button(_cx: &mut TestAppContext) {
    let (mut app, mut window) = open_chooser(Chooser::PopUp { native: false }, "en-US").await;
    screen_reader_opens_and_closes(&mut app, &mut window, "share");
    close_chooser(app, window);
}

#[gpui::test]
async fn two_presses_before_a_redraw_leave_a_pop_up_button_open(_cx: &mut TestAppContext) {
    let (mut app, mut window) = open_chooser(Chooser::PopUp { native: false }, "en-US").await;
    app.counted(WorkBudget::discrete("Press a pop-up button twice"), |_| {
        window.click_twice_before_a_redraw("share");
    });
    assert!(window.visual.debug_bounds("menu-face-0").is_some());
    close_chooser(app, window);
}

#[gpui::test]
async fn a_disabled_menu_button_opens_no_menu(_cx: &mut TestAppContext) {
    let (mut app, mut window) = open_chooser(Chooser::MoreOff, "en-US").await;
    window.activate_accessibility();
    app.settle().unwrap();
    // The tree that the Windows and Linux adapters read says the button is off.
    let tree = window.reader_tree();
    let button = reader_nodes(&tree)
        .into_iter()
        .find(|node| node.label().as_deref() == Some("More"))
        .expect("a screen reader finds the button");
    assert!(button.is_disabled());

    type Press = fn(&mut HarnessWindow);
    let press = |app: &mut FakeApp, window: &mut HarnessWindow, name, press: Press| {
        app.counted(WorkBudget::discrete(name), |_| press(window));
        assert!(window.visual.debug_bounds("menu-face-0").is_none(), "{name} opens a menu");
    };
    press(&mut app, &mut window, "Click a disabled menu button", |window| window.click("share"));
    press(&mut app, &mut window, "Press a disabled menu button as a screen reader", |window| {
        window.screen_reader_click("Button", "More")
    });
    // A button that had the keyboard when it was turned off keeps it.
    window.visual.update(|window, cx| {
        let stage = window.root::<ChooserStage>().flatten().expect("the window shows the chooser");
        stage.read(cx).focus.clone().focus(window, cx);
    });
    app.settle().unwrap();
    assert_eq!(window.focused_aria()["label"], "More");
    press(&mut app, &mut window, "Press Space on a disabled menu button", |window| {
        window.press_space()
    });
    press(&mut app, &mut window, "Press Return on a disabled menu button", |window| {
        window.shortcut("enter")
    });
    close_chooser(app, window);
}

/// Open a pop-up's menu in `language` and check that it reaches `out` points
/// past the button's leading edge.
async fn check_pop_up_menu_edge(native: bool, language: &'static str, out: Pixels) {
    let (app, mut window) = open_chooser(Chooser::PopUp { native }, language).await;
    let button = window.visual.debug_bounds("share").unwrap();
    window.click("share");
    app.settle().unwrap();
    let face = window.visual.debug_bounds("menu-face-0").unwrap();
    // Arabic leads from the right.
    let measured =
        if language == "ar" { face.right() - button.right() } else { button.left() - face.left() };
    assert_eq!(measured, out);
    close_chooser(app, window);
}

// The boards set the menu 31 points before a plain button's leading edge and
// 19 before a filled one's, which has 12 points before its value.

#[gpui::test]
async fn a_plain_pop_ups_menu_lies_where_its_board_sets_it(_cx: &mut TestAppContext) {
    check_pop_up_menu_edge(false, "en-US", px(31.)).await;
}

#[gpui::test]
async fn a_filled_pop_ups_menu_lies_where_its_board_sets_it(_cx: &mut TestAppContext) {
    check_pop_up_menu_edge(true, "en-US", px(19.)).await;
}

#[gpui::test]
async fn a_plain_pop_ups_menu_mirrors_from_the_right(_cx: &mut TestAppContext) {
    check_pop_up_menu_edge(false, "ar", px(31.)).await;
}

#[gpui::test]
async fn a_filled_pop_ups_menu_mirrors_from_the_right(_cx: &mut TestAppContext) {
    check_pop_up_menu_edge(true, "ar", px(19.)).await;
}

#[gpui::test]
async fn an_inline_menu_reads_from_the_right(_cx: &mut TestAppContext) {
    let (app, mut window) = open_chooser(Chooser::InlineMenu, "ar").await;
    let button = window.visual.debug_bounds("share").unwrap();
    let value = painted_words(&mut window, "Only me");
    assert_eq!(value.right(), button.right());
    assert!(value.left() > button.left(), "the arrow stands to the value's left");
    window.click("share");
    app.settle().unwrap();
    let face = window.visual.debug_bounds("menu-face-0").unwrap();
    assert_eq!(face.right(), button.right());
    assert!(face.top() >= button.bottom(), "{face:?} under {button:?}");
    close_chooser(app, window);
}

#[gpui::test]
async fn a_hidden_view_in_the_label_leaves_the_pop_up(_cx: &mut TestAppContext) {
    let (app, mut window) = open_chooser(Chooser::PopUp { native: false }, "en-US").await;
    window.activate_accessibility();
    app.settle().unwrap();
    let tree = window.tree();
    let nodes = tree["nodes"].as_object().unwrap();
    let pop_up = nodes
        .values()
        .find(|node| node["aria"]["label"] == "Share with")
        .expect("the pop-up is in the tree");
    assert_eq!(pop_up["aria"]["role"], "ComboBox", "{pop_up}");
    assert_eq!(pop_up["aria"]["value"], "Only me", "{pop_up}");
    close_chooser(app, window);
}
