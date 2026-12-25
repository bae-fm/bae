use std::{rc::Rc, time::Duration};

use bae_gpui_app_host::screen_reader::screen_reader_opens_and_closes;
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    bridge_words::FactList,
    theme::{GpuiTheme, GpuiWindowTheme, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::Control, focus, pop_up_entries, view_work_counter::ViewWorkCounter, GpuiMenuItem,
    GpuiPopUpButton, MenuDetail, MenuEntry, MenuKind, MenuLines, MenuPlacement, MenuRequest,
    MenuSubmenu, PopUpChoose, PopUpEntry, PopUpOption, Presentations,
};
use bae_gpui_components::GpuiInlineMenu;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, point, px, size, AppContext, Bounds, Context, Entity, FocusHandle, IntoElement, Modifiers,
    MouseButton, ParentElement, Pixels, Point, Render, Styled, TestAppContext, Window,
};

use super::stage::{answering, lines, Fixture};
use crate::component_window::takes_clicks;
use crate::{test_strings::strings_in, FakeApp};

fn submenu(title: &str, entries: Vec<MenuEntry>) -> MenuEntry {
    MenuEntry::Submenu(MenuSubmenu {
        id: title.to_owned().into(),
        title: title.to_owned().into(),
        entries: entries.into(),
        accessory: None,
    })
}

fn choose_value() -> PopUpChoose<u32> {
    Rc::new(|_, _, _| ())
}

fn option(title: &str, value: u32, detail: Option<MenuDetail>) -> PopUpEntry<u32> {
    PopUpEntry::Option(PopUpOption { title: title.to_owned().into(), value, detail })
}

fn described(entry: &MenuEntry) -> String {
    match entry {
        MenuEntry::Item(item) => item.title.to_string(),
        MenuEntry::Divider => "-".into(),
        MenuEntry::Heading(title) => format!("#{title}"),
        MenuEntry::Note(words) => format!("?{words}"),
        MenuEntry::Waiting => "...".into(),
        MenuEntry::Submenu(submenu) => format!(">{}", submenu.title),
    }
}

mod pop_up_builder_lists_options_and_dividers_in_order {
    use super::assert_the_pop_up_checks;

    #[test]
    fn flac() {
        assert_the_pop_up_checks(1, "FLAC");
    }

    #[test]
    fn n2() {
        assert_the_pop_up_checks(2, "n2");
    }

    #[test]
    fn n3() {
        assert_the_pop_up_checks(3, "n3");
    }
}

/// Checks the lines of a pop-up whose value is `selection`, and that the line named `checked`
/// is the one checked.
fn assert_the_pop_up_checks(selection: u32, checked: &str) {
    let choices = vec![
        option("FLAC", 1, None),
        PopUpEntry::Divider,
        option("n2", 2, None),
        option("n3", 3, None),
    ];
    let entries = pop_up_entries(choices, &selection, choose_value());
    assert_eq!(entries.iter().map(described).collect::<Vec<_>>(), ["FLAC", "-", "n2", "n3"]);
    let marked =
        entries.iter().filter(|entry| matches!(entry, MenuEntry::Item(item) if item.checked));
    assert_eq!(marked.map(described).collect::<Vec<_>>(), [checked]);
}

#[test]
fn a_pop_up_option_with_a_detail_becomes_a_two_line_item() {
    let detail = MenuDetail::Text("Juno Vale".into());
    let choices = vec![
        option("Discogs", 1, Some(detail.clone())),
        PopUpEntry::Note("Offline".into()),
        PopUpEntry::Waiting,
    ];
    let entries = pop_up_entries(choices, &1, choose_value());
    let MenuEntry::Item(first) = &entries[0] else { panic!("the first line is an item") };
    assert!(first.detail == Some(detail));
    assert!(first.checked);
    assert_eq!(described(&entries[1]), "?Offline");
    assert!(!entries[2].is_choosable());
}

#[test]
fn the_chosen_option_is_checked_only_once_its_value_is_read() {
    for (detail, checked) in
        [(MenuDetail::Reading, false), (MenuDetail::Text("Juno Vale".into()), true)]
    {
        let entries = pop_up_entries(vec![option("Discogs", 1, Some(detail))], &1, choose_value());
        let MenuEntry::Item(item) = &entries[0] else { panic!("the line is an item") };
        assert_eq!(item.checked, checked);
    }
}

#[gpui::test]
async fn builder_keeps_order_across_sections_loops_and_conditions(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let answers = stage.answers.clone();
    let entries = vec![
        answering("Play", &answers),
        MenuEntry::Divider,
        MenuEntry::Heading("Queue".into()),
        answering("Next", &answers),
        answering("Last", &answers),
        submenu("More", vec![answering("Inside", &answers)]),
    ];
    stage.menu_under_opener(entries);
    let tops: Vec<Pixels> = ["menu-line-0", "menu-line-3", "menu-line-4", "menu-line-5"]
        .into_iter()
        .map(|line| stage.bounds(line).top())
        .collect();
    assert!(tops.windows(2).all(|pair| pair[0] < pair[1]), "{tops:?}");
    let (play, next) = (stage.bounds("menu-line-0"), stage.bounds("menu-line-3"));
    let texts = stage.layers.component.input.painted_texts();
    let (_, heading) = texts.iter().find(|(words, _)| words == "Queue").expect("the heading");
    assert!(play.bottom() <= heading.top() && heading.bottom() <= next.top(), "{heading:?}");
    let divided = stage.layers.component.input.visual.update(|window, _| {
        let scale = window.scale_factor();
        window.painted_quads().into_iter().any(|quad| {
            let top = quad.bounds.origin.y.as_f32() / scale;
            let height = quad.bounds.size.height.as_f32() / scale;
            height == ThemeSpace::HAIRLINE.as_f32()
                && top >= play.bottom().as_f32()
                && top + height <= heading.top().as_f32()
        })
    });
    assert!(divided, "a hairline is painted between Play and Queue");
    stage.keys("down down down down right enter");
    assert_eq!(stage.answers(), ["Inside"]);
    stage.finish();
}

#[gpui::test]
async fn items_keep_their_mark_and_disabled_state(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let checked = GpuiMenuItem::new("A", |_, _| {}).checked(true);
    let off = GpuiMenuItem::new("B", |_, _| panic!("a disabled line was chosen")).enabled(false);
    let id = stage.menu_under_opener(vec![MenuEntry::Item(checked), MenuEntry::Item(off)]);
    let a = stage.node("MenuItemRadio", "A").unwrap();
    let b = stage.node("MenuItemRadio", "B").unwrap();
    assert_eq!(a["aria"]["toggled"], "True", "{a}");
    assert!(takes_clicks(&a), "{a}");
    assert_eq!(b["aria"]["toggled"], "False", "{b}");
    assert!(!takes_clicks(&b), "{b}");
    let middle = stage.bounds("menu-line-1").center();
    stage.click_at(middle);
    assert!(stage.is_open(id), "a click on a disabled line leaves the menu open");
    stage.finish();
}

#[gpui::test]
async fn an_item_describes_its_second_line_and_its_keys(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let mut item = GpuiMenuItem::new("Discogs", |_, _| {});
    item.detail = Some(MenuDetail::Text("Juno Vale".into()));
    item.shortcut = Some("Ctrl+D".into());
    stage.menu_under_opener(vec![MenuEntry::Item(item)]);
    let line = stage.node("MenuItemRadio", "Discogs").expect("the line is in the tree");
    assert_eq!(line["aria"]["description"], "Juno Vale", "{line}");
    assert_eq!(line["aria"]["keyboard_shortcut"], "Ctrl+D", "{line}");
    stage.finish();
}

#[gpui::test]
async fn face_height_follows_the_window(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let answers = stage.answers.clone();
    let id = stage.menu_under_opener(lines(5, &answers));
    // Five lines of a control's height, with the face's padding.
    assert_eq!(stage.bounds("menu-face-0").size.height, px(5. * 24. + 12.));
    stage.update(|stage, window, cx| {
        stage.stack.update(cx, |stack, cx| stack.withdraw(id, window, cx))
    });
    stage.menu_under_opener(lines(100, &answers));
    assert_eq!(stage.bounds("menu-face-0").size.height, px(600. - 8.));
    stage.finish();
}

mod menu_opens_on_the_anchors_display {
    use super::*;

    #[gpui::test]
    async fn below(_cx: &mut TestAppContext) {
        assert_the_menu_opens_inside_its_window(|corner| {
            MenuPlacement::Below(button_ending_at(corner))
        })
        .await;
    }

    #[gpui::test]
    async fn under_trailing(_cx: &mut TestAppContext) {
        assert_the_menu_opens_inside_its_window(|corner| {
            MenuPlacement::UnderTrailing(button_ending_at(corner))
        })
        .await;
    }

    #[gpui::test]
    async fn over(_cx: &mut TestAppContext) {
        assert_the_menu_opens_inside_its_window(|corner| MenuPlacement::Over {
            anchor: button_ending_at(corner),
            inset: px(8.),
            chosen: Some(1),
        })
        .await;
    }

    #[gpui::test]
    async fn at(_cx: &mut TestAppContext) {
        assert_the_menu_opens_inside_its_window(MenuPlacement::At).await;
    }
}

/// A button whose bottom right corner is `corner`.
fn button_ending_at(corner: Point<Pixels>) -> Bounds<Pixels> {
    let button = size(px(120.), px(24.));
    Bounds::new(corner - point(button.width, button.height), button)
}

/// Checks that in each of two windows of different sizes, the menu that `placement` puts at the
/// window's bottom right corner is inside that window.
async fn assert_the_menu_opens_inside_its_window(placement: fn(Point<Pixels>) -> MenuPlacement) {
    let mut first = Fixture::open().await;
    let mut second = Fixture::open().await;
    second.layers.component.input.resize(size(px(500.), px(300.)));
    second.settle();
    for (stage, room) in
        [(&mut first, size(px(800.), px(600.))), (&mut second, size(px(500.), px(300.)))]
    {
        let answers = stage.answers.clone();
        let corner = point(room.width - px(2.), room.height - px(2.));
        stage.menu(lines(3, &answers), placement(corner));
        let face = stage.bounds("menu-face-0");
        let shown = Bounds::new(point(px(0.), px(0.)), room);
        assert!(face.is_contained_within(&shown), "{face:?} is outside {shown:?}");
    }
    second.finish();
    first.finish();
}

#[gpui::test]
async fn a_menu_in_hebrew_stays_in_its_window(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open_in("he").await;
    let answers = stage.answers.clone();
    let button = Bounds::new(point(px(10.), px(100.)), size(px(20.), px(24.)));
    stage.menu(lines(3, &answers), MenuPlacement::Below(button));
    let face = stage.bounds("menu-face-0");
    assert!(face.size.width > button.right(), "{face:?} fits left of {button:?}'s right edge");
    assert_eq!(face.left(), px(4.), "{face:?}");
    stage.finish();
}

#[gpui::test]
async fn menu_flips_above_on_its_display(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let answers = stage.answers.clone();
    let button = gpui::Bounds::new(point(px(100.), px(560.)), size(px(120.), px(24.)));
    stage.menu(lines(3, &answers), MenuPlacement::Below(button));
    let face = stage.bounds("menu-face-0");
    assert!(face.bottom() <= button.top(), "{face:?}");
    assert!(face.top() >= px(0.));
    stage.finish();
}

#[gpui::test]
async fn scroll_range_is_what_the_face_hides(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let answers = stage.answers.clone();
    stage.menu_under_opener(lines(5, &answers));
    let face = stage.bounds("menu-face-0");
    let first = stage.bounds("menu-line-0").top();
    stage.layers.component.input.wheel(face.center(), point(0., -10_000.));
    stage.settle();
    assert_eq!(stage.bounds("menu-line-0").top(), first, "a menu that fits does not scroll");
    stage.keys("escape");
    stage.menu_under_opener(lines(100, &answers));
    let face = stage.bounds("menu-face-0");
    let first = stage.bounds("menu-line-0").top();
    assert_eq!(first - face.top(), px(6.));
    stage.layers.component.input.wheel(face.center(), point(0., -10_000.));
    stage.settle();
    assert_eq!(face.bottom() - stage.bounds("menu-line-99").bottom(), px(6.));
    stage.layers.component.input.wheel(face.center(), point(0., 10_000.));
    stage.settle();
    assert_eq!(stage.bounds("menu-line-0").top(), first);
    stage.finish();
}

#[gpui::test]
async fn showing_a_line_moves_least_far(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let answers = stage.answers.clone();
    stage.menu_under_opener(lines(100, &answers));
    let face = stage.bounds("menu-face-0");
    let first = stage.bounds("menu-line-0").top();
    stage.keys("down");
    stage.keys("down");
    assert_eq!(stage.bounds("menu-line-0").top(), first, "a shown line moves nothing");
    for _ in 0..30 {
        stage.layers.component.input.shortcut("down");
    }
    stage.settle();
    assert_eq!(face.bottom() - stage.bounds("menu-line-31").bottom(), px(6.));
    stage.keys("end");
    assert_eq!(face.bottom() - stage.bounds("menu-line-99").bottom(), px(6.));
    assert!(stage.bounds("menu-line-69").bottom() <= face.top());
    for _ in 0..30 {
        stage.layers.component.input.shortcut("up");
    }
    stage.settle();
    assert_eq!(stage.bounds("menu-line-69").top() - face.top(), px(6.));
    stage.keys("home");
    assert_eq!(stage.bounds("menu-line-0").top(), first);
    stage.finish();
}

#[gpui::test]
async fn panel_fits_and_highlight_scrolls_in(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let answers = stage.answers.clone();
    stage.menu_under_opener(lines(100, &answers));
    let face = stage.bounds("menu-face-0");
    let shown = Bounds::new(point(px(0.), px(0.)), size(px(800.), px(600.)));
    assert!(face.is_contained_within(&shown), "{face:?} is outside {shown:?}");
    assert!(!stage.highlighted("Line 0") && !stage.highlighted("Line 99"));
    let last = stage.bounds("menu-line-99");
    assert!(last.top() >= face.bottom(), "{last:?} below {face:?}");
    stage.input("Highlight the last line", |window| window.shortcut("up"));
    let last = stage.bounds("menu-line-99");
    assert!(last.is_contained_within(&face), "{last:?} is outside {face:?}");
    assert!(stage.highlighted("Line 99"));
    stage.finish();
}

mod face_is_on_whole_points {
    use super::*;

    #[gpui::test]
    async fn at(_cx: &mut TestAppContext) {
        assert_the_face_is_on_whole_points(MenuPlacement::At(point(px(40.3), px(50.7)))).await;
    }

    #[gpui::test]
    async fn over(_cx: &mut TestAppContext) {
        let anchor = Bounds::new(point(px(40.3), px(150.7)), size(px(120.4), px(24.)));
        let placement = MenuPlacement::Over { anchor, inset: px(8.), chosen: Some(1) };
        assert_the_face_is_on_whole_points(placement).await;
    }
}

/// Checks that the place and the size of the face of a menu at `placement` are whole points.
async fn assert_the_face_is_on_whole_points(placement: MenuPlacement) {
    let mut stage = Fixture::open().await;
    let answers = stage.answers.clone();
    stage.menu(lines(3, &answers), placement);
    let face = stage.bounds("menu-face-0");
    assert_eq!(face.origin, point(face.origin.x.round(), face.origin.y.round()));
    assert_eq!(face.size, size(face.size.width.round(), face.size.height.round()));
    stage.finish();
}

#[gpui::test]
async fn a_point_on_a_line_is_the_line(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let answers = stage.answers.clone();
    stage.menu_under_opener(lines(2, &answers));
    // A line's node has the box of the element it names.
    let boxes = ["menu-line-0", "menu-line-1"].map(|line| stage.bounds(line));
    for (line, bounds) in boxes.iter().enumerate() {
        let label = format!("Line {line}");
        let node = stage.node("MenuItemRadio", &label).expect("the line is in the tree");
        let middle = bounds.center();
        let there: Vec<usize> = (0..2).filter(|other| boxes[*other].contains(&middle)).collect();
        let [found] = there[..] else { panic!("lines {there:?} are at the middle of {label}") };
        let id = gpui::ElementId::from(("menu-line", found));
        assert_eq!(node["element_id"], format!("{id:?}"), "{node}");
    }
    stage.finish();
}

#[gpui::test]
async fn a_click_on_a_line_answers_and_gives_the_focus_back(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let answers = stage.answers.clone();
    let id = stage.menu_under_opener(lines(2, &answers));
    let line = stage.bounds("menu-line-1");
    // Over the words, not the space beside them.
    stage.click_at(point(line.left() + px(30.), line.center().y));
    assert_eq!(stage.answers(), ["Line 1"]);
    assert!(!stage.is_open(id));
    assert!(stage.opener_is_focused());
    stage.finish();
}

#[gpui::test]
async fn each_line_is_where_the_menu_draws_it(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let answers = stage.answers.clone();
    stage.menu_under_opener(lines(2, &answers));
    let face = stage.bounds("menu-face-0");
    let (first, second) = (stage.bounds("menu-line-0"), stage.bounds("menu-line-1"));
    assert_eq!(first.left() - face.left(), px(6.));
    assert_eq!(first.bottom(), second.top());
    assert!(stage.node("MenuItemRadio", "Line 0").is_some());
    let line = stage.node("MenuItemRadio", "Line 1").expect("the line is in the tree");
    let id = gpui::ElementId::from(("menu-line", 1usize));
    assert_eq!(line["element_id"], format!("{id:?}"), "{line}");
    stage.click_at(second.center());
    assert_eq!(stage.answers(), ["Line 1"]);
    stage.finish();
}

#[gpui::test]
async fn a_menu_stays_open_while_its_window_takes_the_keys_back(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let answers = stage.answers.clone();
    // The menu opens over a window that has no keys, which then takes them.
    stage.layers.component.input.visual.deactivate_window();
    stage.settle();
    let id = stage.menu_under_opener(lines(2, &answers));
    stage.layers.component.input.visual.update(|window, _| window.activate_window());
    stage.settle();
    assert!(stage.is_open(id));
    stage.finish();
}

#[gpui::test]
async fn a_menu_closes_when_another_window_takes_the_keys(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let answers = stage.answers.clone();
    let id = stage.menu_under_opener(lines(2, &answers));
    stage.layers.component.input.visual.deactivate_window();
    stage.settle();
    assert!(!stage.is_open(id));
    assert!(stage.answers().is_empty());
    stage.finish();
}

#[gpui::test]
async fn a_menu_closes_when_its_window_changes_size(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let answers = stage.answers.clone();
    let id = stage.menu_under_opener(lines(2, &answers));
    stage.layers.component.input.resize(size(px(700.), px(500.)));
    stage.settle();
    assert!(!stage.is_open(id));
    assert!(stage.answers().is_empty());
    stage.finish();
}

/// Which button opens the choices.
#[derive(Clone, Copy)]
enum Chooser {
    PopUp { native: bool },
    InlineMenu,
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
async fn a_screen_reader_opens_and_closes_a_submenu(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let answers = stage.answers.clone();
    let id = stage.menu_under_opener(vec![
        answering("First", &answers),
        submenu("More", vec![answering("Inside", &answers)]),
    ]);
    let component = &mut stage.layers.component;

    screen_reader_opens_and_closes(&mut component.app, &mut component.input, ("menu-line", 1usize));
    assert!(stage.is_open(id), "closing the submenu leaves the menu open");
    stage.finish();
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

mod a_menu_from_right_to_left_lines_up_with_the_right_edge {
    use super::*;

    /// The control that the menu opens beside.
    fn control() -> Bounds<Pixels> {
        Bounds::new(point(px(300.), px(200.)), size(px(120.), px(24.)))
    }

    /// An Arabic window with a menu of three lines open at `placement`.
    async fn opened(placement: MenuPlacement) -> Fixture {
        let mut stage = Fixture::open_in("ar").await;
        let answers = stage.answers.clone();
        stage.menu(lines(3, &answers), placement);
        stage
    }

    #[gpui::test]
    async fn below(_cx: &mut TestAppContext) {
        let mut stage = opened(MenuPlacement::Below(control())).await;
        assert_eq!(stage.bounds("menu-face-0").right(), control().right());
        stage.finish();
    }

    #[gpui::test]
    async fn under_trailing(_cx: &mut TestAppContext) {
        let mut stage = opened(MenuPlacement::UnderTrailing(control())).await;
        // The control's left edge is its trailing one.
        assert_eq!(stage.bounds("menu-face-0").left(), control().left());
        stage.finish();
    }

    #[gpui::test]
    async fn over(_cx: &mut TestAppContext) {
        let placement = MenuPlacement::Over { anchor: control(), inset: px(0.), chosen: Some(1) };
        let mut stage = opened(placement).await;
        // The chosen line's words end where the control's do.
        let words = painted_words(&mut stage.layers.component.input, "Line 1");
        assert_eq!(words.right(), control().right());
        stage.finish();
    }

    #[gpui::test]
    async fn at(_cx: &mut TestAppContext) {
        let mut stage = opened(MenuPlacement::At(point(px(700.), px(300.)))).await;
        assert_eq!(stage.bounds("menu-face-0").right(), px(700.));
        stage.finish();
    }
}

/// Where the window paints `words`.
fn painted_words(window: &mut HarnessWindow, words: &'static str) -> Bounds<Pixels> {
    let painted = window.painted_texts().into_iter().rfind(|(text, _)| text == words);
    painted.expect("the window paints the words").1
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

#[gpui::test]
async fn keyboard_wraps_skips_and_escape_closes_one_level(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let answers = stage.answers.clone();
    let off = GpuiMenuItem::new("Off", |_, _| {}).enabled(false);
    let id = stage.menu_under_opener(vec![
        answering("First", &answers),
        MenuEntry::Item(off),
        MenuEntry::Divider,
        submenu("More", vec![answering("Inside", &answers)]),
    ]);
    stage.keys("down");
    stage.keys("up");
    stage.keys("right");
    assert!(stage.layers.component.input.visual.debug_bounds("menu-face-1").is_some());
    stage.input("Close the submenu", |window| window.shortcut("escape"));
    assert!(stage.layers.component.input.visual.debug_bounds("menu-face-1").is_none());
    assert!(stage.is_open(id));
    stage.keys("down");
    assert!(stage.highlighted("First"), "the highlight wraps past the last line");
    stage.input("Close the menu", |window| window.shortcut("escape"));
    assert!(!stage.is_open(id));
    assert!(stage.opener_is_focused());
    assert!(stage.answers().is_empty());
    stage.finish();
}

#[gpui::test]
async fn type_to_select_forgets_its_prefix_after_a_pause(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let answers = stage.answers.clone();
    let entries = ["Add", "Remove", "Rename"].map(|title| answering(title, &answers));
    stage.menu_under_opener(entries.to_vec());
    stage.keys("r");
    stage.keys("e");
    stage.keys("n");
    assert!(stage.highlighted("Rename"));
    stage.layers.component.app.cx.background_executor.advance_clock(Duration::from_millis(1001));
    stage.settle();
    stage.keys("a");
    assert!(stage.highlighted("Add"));
    stage.keys("space");
    assert!(stage.answers().is_empty(), "a space within a prefix types a space");
    stage.layers.component.app.cx.background_executor.advance_clock(Duration::from_millis(1001));
    stage.settle();
    stage.keys("space");
    assert_eq!(stage.answers(), ["Add"]);
    stage.finish();
}

#[gpui::test]
async fn type_to_select_reads_past_the_marks_of_a_translated_title(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open_in("he").await;
    let answers = stage.answers.clone();
    let title = FactList::joined([Some("Abcd"), Some("efg")], &strings_in("he"));
    assert!(title.starts_with('\u{2067}'), "{title:?}");
    stage.menu_under_opener(vec![answering("Other", &answers), answering(&title, &answers)]);
    stage.input("Type a letter", |window| window.shortcut("a"));
    stage.input("Press the highlighted line", |window| window.shortcut("enter"));
    assert_eq!(stage.answers(), [title]);
    stage.finish();
}

#[gpui::test]
async fn a_submenu_opens_after_the_pointer_rests_on_it(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let answers = stage.answers.clone();
    stage.menu_under_opener(vec![
        submenu(
            "Move to the folder with the very long name of a shared library",
            vec![answering("Inside", &answers)],
        ),
        answering("Other", &answers),
    ]);
    let (more, other) =
        (stage.bounds("menu-line-0").center(), stage.bounds("menu-line-1").center());
    stage.layers.component.input.visual.simulate_mouse_move(more, None, Modifiers::none());
    stage.settle();
    assert!(stage.layers.component.input.visual.debug_bounds("menu-face-1").is_none());
    stage.layers.component.input.visual.simulate_mouse_move(other, None, Modifiers::none());
    stage.settle();
    let budget = WorkBudget::discrete("A submenu's wait that the pointer left")
        .allow_draws(0, "the cancelled wait opens nothing");
    stage.layers.component.app.counted(budget, |app| {
        app.cx.background_executor.advance_clock(Duration::from_millis(180))
    });
    assert!(stage.layers.component.input.visual.debug_bounds("menu-face-1").is_none());
    stage.layers.component.input.visual.simulate_mouse_move(more, None, Modifiers::none());
    stage.settle();
    stage.layers.component.app.cx.background_executor.advance_clock(Duration::from_millis(180));
    stage.settle();
    let parent = stage.bounds("menu-face-0");
    let child = stage.bounds("menu-face-1");
    assert!(child.left() >= parent.right() - px(8.), "{child:?} beside {parent:?}");
    stage.finish();
}

#[gpui::test]
async fn a_submenu_the_pointer_opens_highlights_no_line_until_a_key(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let answers = stage.answers.clone();
    stage.menu_under_opener(vec![submenu("More", vec![answering("Inside", &answers)])]);
    let more = stage.bounds("menu-line-0").center();
    let click = |window: &mut HarnessWindow| window.visual.simulate_click(more, Modifiers::none());
    stage.input("Point at the submenu's line", |window| {
        window.visual.simulate_mouse_move(more, None, Modifiers::none())
    });
    let budget = WorkBudget::discrete("Rest the pointer on the submenu's line")
        .allow_draws(1, "the submenu opens");
    stage.layers.component.app.counted(budget, |app| {
        app.cx.background_executor.advance_clock(Duration::from_millis(180))
    });
    assert!(!stage.highlighted("Inside"), "resting on the line highlights nothing under it");
    stage.input("Click the submenu's line", click);
    assert!(!stage.highlighted("Inside"), "nor does a click on the line");
    stage.input("Move into the submenu with the Right arrow", |window| window.shortcut("right"));
    assert!(stage.highlighted("Inside"), "the Right arrow moves into the submenu");
    stage.input("Click the line of the open submenu", click);
    stage.input("Move into the submenu with Return", |window| window.shortcut("enter"));
    assert!(stage.highlighted("Inside"), "so does Return");
    assert!(stage.answers().is_empty());
    stage.input("Choose the line in the submenu", |window| window.shortcut("enter"));
    assert_eq!(stage.answers(), ["Inside"]);
    stage.finish();
}

#[gpui::test]
async fn a_long_submenu_at_a_lower_corner_stays_in_the_window(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let answers = stage.answers.clone();
    let long = (0..40)
        .map(|line| answering(&format!("Zur Wiedergabeliste hinzufügen {line}"), &answers))
        .collect();
    stage.menu(vec![submenu("More", long)], MenuPlacement::At(point(px(798.), px(598.))));
    stage.keys("down");
    stage.keys("right");
    let parent = stage.bounds("menu-face-0");
    let child = stage.bounds("menu-face-1");
    assert!(child.right() <= parent.left() + px(8.), "{child:?} beside {parent:?}");
    assert!(child.top() >= px(0.) && child.bottom() <= px(600.), "{child:?}");
    stage.keys("end");
    let last = stage.bounds("menu-line-39");
    assert!(child.contains(&last.center()), "{last:?} in {child:?}");
    stage.finish();
}

/// A Hebrew window with an open menu of one submenu, which has room at both of the menu's
/// sides.
async fn open_a_menu_with_a_submenu_in_hebrew() -> Fixture {
    let mut stage = Fixture::open_in("he").await;
    let answers = stage.answers.clone();
    let entries = vec![submenu("More", vec![answering("Inside", &answers)])];
    stage.menu(entries, MenuPlacement::At(point(px(400.), px(100.))));
    stage
}

#[gpui::test]
async fn a_submenu_from_right_to_left_opens_at_the_left(_cx: &mut TestAppContext) {
    let mut stage = open_a_menu_with_a_submenu_in_hebrew().await;
    stage.keys("down left");
    let parent = stage.bounds("menu-face-0");
    let child = stage.bounds("menu-face-1");
    assert_eq!(child.right() - parent.left(), px(4.), "{child:?} beside {parent:?}");
    stage.finish();
}

#[gpui::test]
async fn the_left_key_opens_a_submenu_from_right_to_left(_cx: &mut TestAppContext) {
    let mut stage = open_a_menu_with_a_submenu_in_hebrew().await;
    stage.keys("down");
    stage.input("Open the submenu with the Left arrow", |window| window.shortcut("left"));
    assert!(stage.layers.component.input.visual.debug_bounds("menu-face-1").is_some());
    assert!(stage.highlighted("Inside"), "the submenu's first line is highlighted");
    stage.input("Close the submenu with the Right arrow", |window| window.shortcut("right"));
    assert!(stage.layers.component.input.visual.debug_bounds("menu-face-1").is_none());
    assert!(stage.layers.component.input.visual.debug_bounds("menu-face-0").is_some());
    stage.finish();
}

#[gpui::test]
async fn menu_keeps_current_row_visible(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let answers = stage.answers.clone();
    let request = MenuRequest {
        entries: lines(60, &answers),
        kind: MenuKind::Menu,
        placement: MenuPlacement::At(point(px(780.), px(580.))),
        highlighted: Some(50),
    };
    stage
        .update(|stage, window, cx| {
            stage.stack.update(cx, |stack, cx| stack.open_menu(request, window, cx))
        })
        .expect("the menu opens");
    let face = stage.bounds("menu-face-0");
    let row = stage.bounds("menu-line-50");
    assert!(face.contains(&row.center()), "{row:?} in {face:?}");
    stage.keys("enter");
    assert_eq!(stage.answers(), ["Line 50"]);
    stage.finish();
}

#[gpui::test]
async fn focus_returns_after_nested_menu(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let answers = stage.answers.clone();
    let id = stage.menu_under_opener(vec![submenu("More", vec![answering("Inside", &answers)])]);
    stage.keys("down");
    stage.keys("right");
    stage.keys("enter");
    assert_eq!(stage.answers(), ["Inside"]);
    assert!(!stage.is_open(id));
    assert!(stage.opener_is_focused());

    // With the control gone, the one after it takes the keys.
    stage.menu_under_opener(lines(1, &answers));
    stage.update(|stage, _, cx| {
        stage.has_opener = false;
        cx.notify();
    });
    stage.layers.component.input.visual.update(|window, cx| {
        window.simulate_next_frame(cx);
    });
    stage.settle();
    assert!(stage.layers.component.input.visual.debug_bounds("menu-face-0").is_none());
    assert!(stage.update(|stage, window, _| stage.next.is_focused(window)));
    assert_eq!(stage.answers(), ["Inside"], "a menu of a control that left chooses nothing");
    stage.finish();
}

#[gpui::test]
async fn right_click_menu_key_and_shift_f10_open_a_rows_menu(_cx: &mut TestAppContext) {
    let mut stage = Fixture::open().await;
    let row = stage.bounds("row");
    stage.layers.component.input.visual.simulate_mouse_down(
        row.center(),
        MouseButton::Right,
        Modifiers::none(),
    );
    stage.settle();
    assert_eq!(stage.bounds("menu-face-0").origin, row.center());
    stage.keys("escape");
    assert!(stage.update(|stage, window, _| stage.row.is_focused(window)));
    for keys in ["menu", "shift-f10"] {
        stage.input("Open the row's menu from the keyboard", |window| window.shortcut(keys));
        assert!(stage.highlighted("Play"), "{keys}");
        stage.keys("escape");
    }
    stage.keys("shift-f10");
    stage.update(|stage, _, cx| {
        stage.has_row = false;
        cx.notify();
    });
    stage.layers.component.input.shortcut("enter");
    stage.settle();
    assert!(stage.answers().is_empty(), "a recycled row's command does nothing");
    stage.finish();
}
