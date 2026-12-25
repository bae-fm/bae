use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    appearance_preferences::{GpuiAppearance, GpuiAppearanceMode},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        AccentChoice, GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiWindowTheme, SurfaceTone,
        ThemeOpacity,
    },
};
use bae_gpui_bae_kit_views::{
    choice_group::{Choice, ChoiceGroup},
    control::Control,
    focus,
    view_work_counter::ViewWorkCounter,
    ButtonAction, ButtonKind, GpuiAccentPicker, GpuiButton, GpuiCheckbox, GpuiPopUpButton,
    GpuiSwitch, Presentations,
};
use bae_gpui_components::{
    GpuiDisclosure, GpuiIconButton, GpuiPictureChoice, GpuiRadio, GpuiSegmentedControl,
    GpuiStepper, IconButtonLook, Segment,
};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, point, prelude::FluentBuilder, px, AnyElement, App, AppContext, Context, FocusHandle,
    InteractiveElement, IntoElement, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Render, SharedString, Styled, TestAppContext, Window,
    WindowAppearance, WindowHandle,
};

use crate::painted_scene::{Painted, Painter};
use crate::{test_strings::strings_in, FakeApp};

struct BoxedButtonFixture {
    focus: FocusHandle,
    theme: GpuiTheme,
}

impl Render for BoxedButtonFixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let button = GpuiIconButton {
            control: Control::new("shuffle", "Shuffle", &self.focus),
            icon: "shuffle.svg",
            icon_size: GpuiThemeIcon::LARGE,
            help: None,
            value: None,
            look: IconButtonLook::Boxed { small: false },
            theme: self.theme,
        }
        .element(ButtonAction::Press, |_, _| {}, cx);
        ViewWorkCounter::root(div().p_4().child(button), cx)
    }
}

#[gpui::test]
async fn boxed_icon_button_mixes_primary_text_into_its_fill_on_hover(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
    let (counter, opening) = app.cx.update(|cx| {
        let counter = ViewWorkCounter::install(cx);
        let opening = cx.open_window(Default::default(), move |_, cx| {
            cx.new(|cx| BoxedButtonFixture { focus: cx.focus_handle(), theme })
        });
        (counter, opening)
    });
    app.cx.run_until_parked();
    let window = opening.await.unwrap();
    let mut input = HarnessWindow::new(window.into(), &app.cx);
    input.set_viewport();
    app.settle().unwrap();

    let bounds = input.visual.debug_bounds("shuffle").unwrap();
    counter.take();
    input.visual.simulate_mouse_move(bounds.center(), None, Modifiers::none());
    app.settle().unwrap();
    WorkBudget::discrete("Hover over the boxed icon button").check(&counter.take()).unwrap();

    let expected: gpui::Background = theme
        .surfaces()
        .control
        .blend(theme.color(GpuiThemeColor::TEXT_PRIMARY).opacity(0.15))
        .into();
    assert!(input.paints_fill(bounds, expected));
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

struct OverlayButtonFixture {
    root: FocusHandle,
    focus: FocusHandle,
    theme: GpuiTheme,
}

impl Render for OverlayButtonFixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let button = GpuiIconButton {
            control: Control::new("options", "Options", &self.focus),
            icon: "more_horiz.svg",
            icon_size: GpuiThemeIcon::MEDIUM,
            help: None,
            value: None,
            look: IconButtonLook::Overlay,
            theme: self.theme,
        }
        .element(ButtonAction::Press, |_, _| {}, cx);
        ViewWorkCounter::root(focus::window_root(div().p_4(), &self.root).child(button), cx)
    }
}

#[gpui::test]
async fn keyboard_focus_rings_a_round_button_with_an_outline(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
    let (counter, opening) = app.cx.update(|cx| {
        let counter = ViewWorkCounter::install(cx);
        let opening = cx.open_window(Default::default(), move |window, cx| {
            cx.new(|cx| {
                let root = cx.focus_handle();
                root.focus(window, cx);
                OverlayButtonFixture { root, focus: cx.focus_handle(), theme }
            })
        });
        (counter, opening)
    });
    app.cx.run_until_parked();
    let window = opening.await.unwrap();
    let mut input = HarnessWindow::new(window.into(), &app.cx);
    input.set_viewport();
    app.settle().unwrap();

    let bounds = input.visual.debug_bounds("options").unwrap();
    counter.take();
    input.shortcut("tab");
    app.settle().unwrap();
    WorkBudget::discrete("Tab to the overlay button").check(&counter.take()).unwrap();

    let ring = bounds.dilate(px(3.));
    input.visual.update(|window, _| {
        let scale = window.scale_factor();
        let outlines = window
            .painted_quads()
            .into_iter()
            .filter(|quad| quad.bounds == ring.scale(scale))
            .collect::<Vec<_>>();
        // GPUI paints a hollow quad as strips, each masked from the whole quad.
        assert!(!outlines.is_empty(), "a ring 3 points outside the button");
        let radius = (ring.size.width / 2.).scale(scale);
        for outline in outlines {
            assert!(outline.background.is_transparent(), "the ring leaves the button's fill");
            assert_eq!(outline.border_widths, gpui::Edges::all(px(3.).scale(scale)));
            assert_eq!(outline.corner_radii, gpui::Corners::all(radius), "the ring is a circle");
        }
        window.remove_window();
    });
    app.finish();
}

struct CheckboxFixture {
    focus: FocusHandle,
    enabled: bool,
    checked: bool,
    activations: usize,
    theme: GpuiTheme,
}

impl Render for CheckboxFixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme;
        let checkbox = GpuiCheckbox {
            control: Control::new("group-by-artist", "Group by artist", &self.focus)
                .enabled(self.enabled),
            checked: self.checked,
            alert: false,
            rtl: false,
            theme,
        }
        .on_change(
            cx.listener(|view, checked: &bool, _, cx| {
                view.checked = *checked;
                view.activations += 1;
                cx.notify();
            }),
            cx,
        );
        ViewWorkCounter::root(div().p_4().child(checkbox), cx)
    }
}

#[gpui::test]
async fn checkbox_changes_once_per_enabled_release(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    app.settle().unwrap();
    let (counter, opening) = app.cx.update(|cx| {
        let counter = ViewWorkCounter::install(cx);
        let opening = cx.open_window(Default::default(), |_, cx| {
            cx.new(|cx| CheckboxFixture {
                focus: cx.focus_handle(),
                enabled: true,
                checked: false,
                activations: 0,
                theme: GpuiTheme::resolve(Default::default(), WindowAppearance::Light),
            })
        });
        (counter, opening)
    });
    app.cx.run_until_parked();
    let window = opening.await.unwrap();
    let mut input = HarnessWindow::new(window.into(), &app.cx);
    input.set_viewport();
    app.settle().unwrap();
    counter.take();
    input.click("group-by-artist");
    app.settle().unwrap();
    WorkBudget::discrete("Check the checkbox").check(&counter.take()).unwrap();
    assert!(app.cx.read(|cx| window.read(cx).unwrap().checked));
    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().activations), 1);
    counter.take();
    let position = input.visual.debug_bounds("group-by-artist").unwrap().center();
    input.visual.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position,
        modifiers: Modifiers::none(),
        click_count: 1,
        first_mouse: false,
    });
    let outside = point(px(790.), px(590.));
    input.visual.simulate_event(MouseMoveEvent {
        position: outside,
        pressed_button: Some(MouseButton::Left),
        modifiers: Modifiers::none(),
    });
    input.visual.simulate_event(MouseUpEvent {
        button: MouseButton::Left,
        position: outside,
        modifiers: Modifiers::none(),
        click_count: 1,
    });
    app.settle().unwrap();
    WorkBudget::discrete("Release outside the checkbox")
        .allow_draws(3, "The pointer crosses the checkbox boundary during the drag")
        .check(&counter.take())
        .unwrap();
    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().activations), 1);
    app.cx.update(|cx| {
        window
            .update(cx, |view, _, cx| {
                view.enabled = false;
                cx.notify();
            })
            .unwrap();
    });
    app.settle().unwrap();
    counter.take();
    input.click("group-by-artist");
    app.settle().unwrap();
    WorkBudget::discrete("Press a disabled checkbox").check(&counter.take()).unwrap();
    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().activations), 1);
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

/// Draws one control, turned on or off.
type DrawControl = Box<dyn Fn(bool, &mut Window, &mut App) -> AnyElement>;

/// A control that is off, or one that is on under a view at the off opacity.
struct Dimmed {
    enabled: bool,
    control: DrawControl,
}

impl Render for Dimmed {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let control = (self.control)(self.enabled, window, cx);
        div().p_4().flex().when(self.enabled, |view| view.opacity(ThemeOpacity::OFF)).child(control)
    }
}

/// Checks that the control `make` builds paints, turned off, what it paints turned on under a
/// view at the off opacity, and returns that painting.
fn assert_a_turned_off_control_dims_once(
    make: impl Fn(&mut Window, &mut App) -> DrawControl,
) -> Painted {
    let mut painter = Painter::new();
    let mut paint = |enabled| {
        painter.paint(|window, cx| {
            let control = make(window, cx);
            cx.new(|_| Dimmed { enabled, control })
        })
    };
    let off = paint(false);
    let wanted = paint(true);
    assert!(!off.sprites.is_empty(), "the control paints its words");
    assert_eq!(off, wanted);
    off
}

#[test]
fn disabled_checkbox_dims_to_off() {
    let off = assert_a_turned_off_control_dims_once(|_, cx| {
        let focus = cx.focus_handle();
        Box::new(move |enabled, window, cx| {
            GpuiCheckbox {
                control: Control::new("group-by-artist", "Group by artist", &focus)
                    .enabled(enabled),
                checked: true,
                alert: false,
                rtl: false,
                theme: GpuiTheme::resolve(Default::default(), window.appearance()),
            }
            .on_change(|_, _, _| {}, cx)
        })
    });
    assert!(!off.quads.is_empty(), "the checked box paints its fill");
}

#[test]
fn disabled_dims_to_off() {
    assert_a_turned_off_control_dims_once(|_, cx| {
        let focus = cx.focus_handle();
        Box::new(move |enabled, window, cx| {
            GpuiButton { kind: ButtonKind::Plain, ..Default::default() }.element(
                Control::new("albums", "Albums", &focus).enabled(enabled),
                GpuiTheme::resolve(Default::default(), window.appearance()),
                ButtonAction::Press,
                |_, _| {},
                cx,
            )
        })
    });
}

fn assert_a_turned_off_pop_up_dims_once(native: bool) {
    let off = assert_a_turned_off_control_dims_once(|window, cx| {
        let theme = GpuiTheme::resolve(Default::default(), window.appearance());
        let window_theme = GpuiWindowTheme::fixed(theme, cx);
        let strings = cx.new(|_| strings_in("en"));
        let root = cx.focus_handle();
        let stack = cx.new(|cx| Presentations::new(root, window_theme, strings, true, window, cx));
        let focus = cx.focus_handle();
        Box::new(move |enabled, _, _| {
            GpuiPopUpButton {
                control: Control::new("share", "Share with", &focus).enabled(enabled),
                value: "Only me".into(),
                entries: std::rc::Rc::new(|_| Vec::new()),
                native,
                width: None,
                stack: stack.clone(),
                theme,
            }
            .into_any_element()
        })
    });
    assert!(!off.quads.is_empty(), "the pop-up button paints its fill");
}

#[test]
fn a_turned_off_custom_pop_up_dims_once() {
    assert_a_turned_off_pop_up_dims_once(false);
}

#[test]
fn a_turned_off_native_pop_up_dims_once() {
    assert_a_turned_off_pop_up_dims_once(true);
}

#[test]
fn back_points_against_the_reading_direction() {
    assert_eq!(TextDirection::translated(&strings_in("en")).back_symbol(), "chevron_left.svg");
    assert_eq!(TextDirection::translated(&strings_in("ar")).back_symbol(), "chevron_right.svg");
    assert_eq!(TextDirection::translated(&strings_in("he")).back_symbol(), "chevron_right.svg");
}

#[test]
fn arrow_message_turns_for_right_to_left() {
    for language in ["ar", "he"] {
        assert_eq!(text!(strings_in(language), Localizable, "%@ → %@", "1", "2"), "1 ← 2");
    }
    assert_eq!(text!(strings_in("fr"), Localizable, "%@ → %@", "1", "2"), "1 → 2");
}

mod checked_box_takes_the_accent {
    use super::{assert_a_checked_box_takes_the_accent, AccentChoice};

    #[test]
    fn orchid() {
        assert_a_checked_box_takes_the_accent(AccentChoice::Orchid);
    }

    #[test]
    fn mint() {
        assert_a_checked_box_takes_the_accent(AccentChoice::Mint);
    }
}

fn assert_a_checked_box_takes_the_accent(accent: AccentChoice) {
    let painted = Painter::new().paint(|_, cx| {
        let preferences = GpuiAppearance { accent, ..Default::default() };
        cx.new(|cx| CheckboxFixture {
            focus: cx.focus_handle(),
            enabled: true,
            checked: true,
            activations: 0,
            theme: GpuiTheme::resolve(preferences, WindowAppearance::Light),
        })
    });
    let fill = gpui::Background::from(accent.colors().fill);
    assert!(painted.quads.iter().any(|quad| quad.background == fill), "{:?}", painted.quads);
}

#[test]
fn theme_accent_is_the_chosen_accent() {
    for accent in [AccentChoice::Mint, AccentChoice::Orchid] {
        let theme = GpuiTheme::resolve(
            GpuiAppearance { accent, ..Default::default() },
            WindowAppearance::Light,
        );
        assert_eq!(theme.accent(), accent.colors().light);
    }
}

#[test]
fn live_background_tones() {
    for (mode, system, appearance) in [
        (GpuiAppearanceMode::Light, WindowAppearance::Dark, WindowAppearance::Light),
        (GpuiAppearanceMode::Dark, WindowAppearance::Light, WindowAppearance::Dark),
    ] {
        for &tone in SurfaceTone::CHOICES {
            let theme =
                GpuiTheme::resolve(GpuiAppearance { mode, tone, ..Default::default() }, system);
            assert_eq!(theme.surfaces().background, tone.surfaces(appearance).background);
        }
    }
}

struct ChoicesFixture {
    root: FocusHandle,
    stepper: FocusHandle,
    switch: FocusHandle,
    direction: TextDirection,
    selected: SharedString,
    reversed: bool,
    value: i32,
    on: bool,
    changes: usize,
    steps: usize,
    toggles: usize,
}

impl Render for ChoicesFixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
        let mut segments = vec![
            Segment { choice: Choice::new("one", "One"), icon: None },
            Segment { choice: Choice { enabled: false, ..Choice::new("two", "Two") }, icon: None },
            Segment { choice: Choice::new("three", "Three"), icon: None },
            Segment { choice: Choice::new("four", "Four"), icon: None },
        ];
        if self.reversed {
            segments.reverse();
        }
        let choose = cx.listener(|view, id: &SharedString, _, cx| {
            view.selected = id.clone();
            view.changes += 1;
            cx.notify();
        });
        let choices = GpuiSegmentedControl {
            group: ChoiceGroup {
                id: "choices".into(),
                label: "Options".into(),
                selected: Some(self.selected.clone()),
                enabled: true,
                direction: self.direction,
                theme,
            },
            segments,
            fills_width: false,
        }
        .element(choose, window, cx);
        let step = cx.listener(|view, count: &i32, _, cx| {
            view.value = *count;
            view.steps += 1;
            cx.notify();
        });
        let stepper = GpuiStepper {
            control: Control::new("count", "Count", &self.stepper),
            value: self.value,
            theme,
        }
        .on_change(move |value, window, cx| step(&value, window, cx), cx);
        let change = cx.listener(|view, on: &bool, _, cx| {
            view.on = *on;
            view.toggles += 1;
            cx.notify();
        });
        let switch = GpuiSwitch {
            control: Control::new("restore", "Restore on launch", &self.switch),
            on: self.on,
            direction: TextDirection::LeftToRight,
            theme,
        }
        .on_change(move |on, window, cx| change(&on, window, cx), cx);
        let root = focus::window_root(div().p_4().flex().items_center().gap_4(), &self.root)
            .child(choices)
            .child(stepper)
            .child(switch);
        ViewWorkCounter::root(root, cx)
    }
}

async fn open_choices(
    app: &FakeApp,
    direction: TextDirection,
) -> (ViewWorkCounter, WindowHandle<ChoicesFixture>, HarnessWindow) {
    let (counter, opening) = app.cx.update(|cx| {
        let counter = ViewWorkCounter::install(cx);
        let opening = cx.open_window(Default::default(), move |window, cx| {
            cx.new(|cx| {
                let root = cx.focus_handle();
                window.focus(&root, cx);
                ChoicesFixture {
                    root,
                    stepper: cx.focus_handle(),
                    switch: cx.focus_handle(),
                    direction,
                    selected: "one".into(),
                    reversed: false,
                    value: 1,
                    on: false,
                    changes: 0,
                    steps: 0,
                    toggles: 0,
                }
            })
        });
        (counter, opening)
    });
    app.cx.run_until_parked();
    let window = opening.await.unwrap();
    let mut input = HarnessWindow::new(window.into(), &app.cx);
    input.set_viewport();
    app.settle().unwrap();
    (counter, window, input)
}

/// Two choices in a column wider than they are.
struct ColumnOfChoices;

impl Render for ColumnOfChoices {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
        let segment = |id: &'static str, label: &'static str| Segment {
            choice: Choice::new(id, label),
            icon: None,
        };
        let choices = GpuiSegmentedControl {
            group: ChoiceGroup {
                id: "choices".into(),
                label: "Options".into(),
                selected: Some("one".into()),
                enabled: true,
                direction: TextDirection::LeftToRight,
                theme,
            },
            segments: vec![segment("one", "One"), segment("two", "Two")],
            fills_width: false,
        }
        .element(|_, _, _| {}, window, cx);
        div().w(px(600.)).flex().flex_col().child(choices)
    }
}

#[gpui::test]
async fn choices_that_do_not_fill_keep_their_width_in_a_column(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let opening =
        app.cx.update(|cx| cx.open_window(Default::default(), |_, cx| cx.new(|_| ColumnOfChoices)));
    app.cx.run_until_parked();
    let window = opening.await.unwrap();
    let mut input = HarnessWindow::new(window.into(), &app.cx);
    input.set_viewport();
    app.settle().unwrap();
    let painted = input.painted_semantics();
    let found = |native: &str| painted.iter().rev().find(|(said, _)| said.native == native);
    let (_, track) = found("RadioGroup").expect("the choices are one group");
    let (_, last) = found("RadioButton").expect("the group has choices");
    // The track ends its own padding after its last choice.
    assert_eq!(track.right() - last.right(), px(3.));
}

#[gpui::test]
async fn arrows_keep_choice_focus_after_reordering(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (counter, window, mut input) = open_choices(&app, TextDirection::LeftToRight).await;
    counter.take();
    input.shortcut("tab right");
    app.settle().unwrap();
    WorkBudget::discrete("Move focus into choices and select the next enabled option")
        .allow_draws(4, "Tab and Right are separate inputs")
        .check(&counter.take())
        .unwrap();
    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().selected.clone()).as_ref(), "three");
    input.press_space();
    app.settle().unwrap();
    WorkBudget::discrete("Press Space on the selected option").check(&counter.take()).unwrap();
    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().changes), 1);

    app.cx.update(|cx| {
        window
            .update(cx, |view, _, cx| {
                view.reversed = true;
                cx.notify();
            })
            .unwrap();
    });
    app.settle().unwrap();
    counter.take();
    input.activate_accessibility();
    app.settle().unwrap();
    WorkBudget::discrete("Activate the reader")
        .allow_draws(1, "GPUI draws its active accessibility tree")
        .check(&counter.take())
        .unwrap();
    let tree = input.tree();
    let nodes = tree["nodes"].as_object().unwrap();
    let selected = input.focused_aria();
    assert_eq!(selected["label"], "Three");
    assert_eq!(selected["role"], "RadioButton");
    assert_eq!(selected["toggled"], "True");
    let groups =
        nodes.values().filter(|node| node["aria"]["role"] == "RadioGroup").collect::<Vec<_>>();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0]["aria"]["label"], "Options");
    let radios = groups[0]["children"].as_array().unwrap();
    assert_eq!(
        radios.iter().filter(|id| nodes[id.as_str().unwrap()]["aria"]["toggled"] == "True").count(),
        1
    );
    let disabled =
        radios.iter().find(|id| nodes[id.as_str().unwrap()]["aria"]["label"] == "Two").unwrap();
    assert!(nodes[disabled.as_str().unwrap()]["aria"]["on_action"].is_null());
    assert!(input.visual.debug_bounds("three").is_some());

    input.shortcut("tab");
    app.settle().unwrap();
    assert_eq!(input.focused_aria()["label"], "Count");
    counter.take();
    input.shortcut("down");
    app.settle().unwrap();
    WorkBudget::discrete("Step down at the lower limit").check(&counter.take()).unwrap();
    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().value), 1);
    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().steps), 0);
    app.cx.update(|cx| {
        window
            .update(cx, |view, _, cx| {
                view.value = 99;
                cx.notify();
            })
            .unwrap();
    });
    app.settle().unwrap();
    counter.take();
    input.shortcut("up");
    app.settle().unwrap();
    WorkBudget::discrete("Step up at the upper limit").check(&counter.take()).unwrap();
    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().value), 99);
    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().steps), 0);

    counter.take();
    input.shortcut("down");
    app.settle().unwrap();
    WorkBudget::discrete("Step down from the upper limit").check(&counter.take()).unwrap();
    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().value), 98);
    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().steps), 1);

    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

struct NamedGroupsFixture;

impl Render for NamedGroupsFixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let strings = strings_in("en");
        let direction = TextDirection::translated(&strings);
        let accent = AccentChoice::Mint;
        let theme = GpuiTheme::resolve(
            GpuiAppearance { accent, ..Default::default() },
            WindowAppearance::Light,
        );
        let radio = ChoiceGroup {
            id: "grouping".into(),
            label: "Grouping".into(),
            selected: Some("albums".into()),
            enabled: true,
            direction,
            theme,
        }
        .element(
            div().flex().flex_col(),
            vec![Choice::new("artists", "Artists"), Choice::new("albums", "Albums")],
            |_, choice, selected| GpuiRadio::row(&choice.label, None, selected, direction, theme),
            |_, _, _| {},
            window,
            cx,
        );
        let pictures = GpuiPictureChoice {
            group: ChoiceGroup {
                id: "detail".into(),
                label: "Detail".into(),
                selected: Some("more-detail".into()),
                enabled: true,
                direction,
                theme,
            },
            choices: [
                Choice::new("less-detail", "Less detail"),
                Choice::new("more-detail", "More detail"),
            ]
            .map(|choice| {
                (choice, div().size(px(40.)).bg(theme.surfaces().tile).into_any_element())
            })
            .into(),
        }
        .element(|_, _, _| {}, window, cx);
        let strings = cx.new(|_| strings);
        let swatches =
            GpuiAccentPicker::element("accent", accent, theme, &strings, |_, _, _| {}, window, cx);
        ViewWorkCounter::root(
            div().p_4().flex().flex_col().gap_4().child(radio).child(pictures).child(swatches),
            cx,
        )
    }
}

#[gpui::test]
async fn named_choice_groups_expose_one_selected_child(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (counter, opening) = app.cx.update(|cx| {
        let counter = ViewWorkCounter::install(cx);
        let opening = cx.open_window(Default::default(), |_, cx| cx.new(|_| NamedGroupsFixture));
        (counter, opening)
    });
    app.cx.run_until_parked();
    let window = opening.await.unwrap();
    let mut input = HarnessWindow::new(window.into(), &app.cx);
    input.set_viewport();
    app.settle().unwrap();
    counter.take();
    input.activate_accessibility();
    app.settle().unwrap();
    WorkBudget::discrete("Activate the reader for the choice groups")
        .allow_draws(1, "GPUI draws its active accessibility tree")
        .check(&counter.take())
        .unwrap();

    let tree = input.tree();
    let nodes = tree["nodes"].as_object().unwrap();
    for (name, label, id) in [
        ("Grouping", "Albums", "albums"),
        ("Detail", "More detail", "more-detail"),
        ("Accent", "Mint", "mint"),
    ] {
        let group = nodes
            .values()
            .find(|node| node["aria"]["role"] == "RadioGroup" && node["aria"]["label"] == name)
            .unwrap_or_else(|| panic!("The window has no choice group named {name}"));
        let mut selected = group["children"]
            .as_array()
            .unwrap()
            .iter()
            .map(|child| &nodes[child.as_str().unwrap()])
            .filter(|node| node["aria"]["toggled"] == "True");
        let child = selected.next().expect("the group has a selected choice");
        assert!(selected.next().is_none(), "{name} has more than one selected choice");
        assert_eq!(child["aria"]["role"], "RadioButton");
        assert_eq!(child["aria"]["label"], label);
        assert_eq!(child["element_id"], format!("{:?}", gpui::ElementId::from(id)));
        assert!(input.visual.debug_bounds(id).is_some());
    }
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn horizontal_arrows_follow_right_to_left_choices(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let direction = TextDirection::translated(&strings_in("ar"));
    let (counter, window, mut input) = open_choices(&app, direction).await;
    let start = input.visual.debug_bounds("one").unwrap().center();
    let next = input.visual.debug_bounds("three").unwrap().center();
    let end = input.visual.debug_bounds("four").unwrap().center();
    assert!(start.x > next.x && next.x > end.x);

    input.shortcut("tab");
    app.settle().unwrap();
    for (index, (key, expected)) in
        [("right", "four"), ("left", "one"), ("left", "three")].into_iter().enumerate()
    {
        counter.take();
        input.shortcut(key);
        app.settle().unwrap();
        WorkBudget::discrete("Select a choice with a horizontal arrow")
            .check(&counter.take())
            .unwrap();
        app.cx.read(|cx| {
            let view = window.read(cx).unwrap();
            assert_eq!(view.selected.as_ref(), expected);
            assert_eq!(view.changes, index + 1);
        });
    }
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

fn painted_switch_knob(input: &mut HarnessWindow) -> gpui::Point<gpui::Pixels> {
    let track = input.visual.debug_bounds("restore").unwrap();
    input.visual.update(|window, _| {
        let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
        let knob = gpui::solid_background(theme.color(GpuiThemeColor::ON_FILL));
        let scale = window.scale_factor();
        let track = track.scale(scale);
        let quad = window
            .painted_quads()
            .into_iter()
            .find(|quad| quad.background == knob && track.contains(&quad.bounds.center()))
            .expect("the switch paints a knob inside its track");
        let center = quad.bounds.center();
        point(px(center.x.as_f32() / scale), px(center.y.as_f32() / scale))
    })
}

#[gpui::test]
async fn switch_moves_once_per_activation_and_stops_requesting_frames(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (counter, window, mut input) = open_choices(&app, TextDirection::LeftToRight).await;
    let track = input.visual.debug_bounds("restore").unwrap();
    let off = painted_switch_knob(&mut input);
    assert!(off.x < track.center().x);
    counter.take();
    input.visual.simulate_mouse_down(track.center(), MouseButton::Left, Modifiers::none());
    assert_eq!(painted_switch_knob(&mut input), off);
    input.visual.simulate_mouse_up(track.center(), MouseButton::Left, Modifiers::none());
    let on = painted_switch_knob(&mut input);
    assert!(on.x > track.center().x);
    app.settle().unwrap();
    WorkBudget::discrete("Change the switch").check(&counter.take()).unwrap();
    assert_eq!(painted_switch_knob(&mut input), on);
    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().toggles), 1);

    input.press_space();
    assert_eq!(painted_switch_knob(&mut input), off);
    app.settle().unwrap();
    WorkBudget::discrete("Change the switch with Space").check(&counter.take()).unwrap();
    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().toggles), 2);

    app.settle().unwrap();
    input.visual.update(|window, cx| assert_eq!(window.simulate_next_frame(cx), 0));
    WorkBudget::discrete("Leave the switch at rest")
        .allow_draws(0, "The switch has no motion to finish")
        .check(&counter.take())
        .unwrap();
    assert_eq!(painted_switch_knob(&mut input), off);

    input.activate_accessibility();
    app.settle().unwrap();
    WorkBudget::discrete("Activate the reader for the switch")
        .allow_draws(1, "GPUI draws its active accessibility tree")
        .check(&counter.take())
        .unwrap();
    input.click_accessible("Switch", "Restore on launch", "restore");
    app.settle().unwrap();
    WorkBudget::discrete("Click the named switch").check(&counter.take()).unwrap();
    assert_eq!(painted_switch_knob(&mut input), on);
    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().toggles), 3);

    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

/// A section header beside its surface's default button.
struct HeaderBesideDefault {
    root: FocusHandle,
    header: FocusHandle,
    group: FocusHandle,
    done: FocusHandle,
    strings: Strings,
    theme: GpuiTheme,
    expanded: bool,
    presses: usize,
}

impl Render for HeaderBesideDefault {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let toggle = cx.listener(|view, expanded: &bool, _, cx| {
            view.expanded = *expanded;
            cx.notify();
        });
        let header = GpuiDisclosure {
            control: Control::new("advanced", "Advanced", &self.header),
            group_focus: self.group.clone(),
            label: "Advanced".into_any_element(),
            expanded: self.expanded,
            direction: TextDirection::LeftToRight,
            theme: self.theme,
        }
        .element(
            &self.strings,
            || vec![div().debug_selector(|| "advanced-row".into()).h_4().into_any_element()],
            move |expanded, window, cx| toggle(&expanded, window, cx),
            window,
            cx,
        );
        let press = cx.listener(|view, _: &(), _, _| view.presses += 1);
        let done = GpuiButton::default().element(
            Control::new("done", "Done", &self.done),
            self.theme,
            ButtonAction::Default,
            move |window, cx| press(&(), window, cx),
            cx,
        );
        let root = focus::window_root(div().p_4(), &self.root).child(header).child(done);
        ViewWorkCounter::root(root, cx)
    }
}

#[gpui::test]
async fn return_on_a_section_header_leaves_the_default_button_alone(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
    let (counter, opening) = app.cx.update(|cx| {
        let counter = ViewWorkCounter::install(cx);
        let opening = cx.open_window(Default::default(), move |window, cx| {
            cx.new(|cx| {
                let root = cx.focus_handle();
                window.focus(&root, cx);
                HeaderBesideDefault {
                    root,
                    header: cx.focus_handle(),
                    group: cx.focus_handle(),
                    done: cx.focus_handle(),
                    strings: strings_in("en-US"),
                    theme,
                    expanded: false,
                    presses: 0,
                }
            })
        });
        (counter, opening)
    });
    app.cx.run_until_parked();
    let window = opening.await.unwrap();
    let mut input = HarnessWindow::new(window.into(), &app.cx);
    input.set_viewport();
    app.settle().unwrap();
    input.shortcut("tab");
    app.settle().unwrap();
    counter.take();

    input.shortcut("enter");
    app.settle().unwrap();
    WorkBudget::discrete("Press Return on a section header").check(&counter.take()).unwrap();
    assert!(input.visual.debug_bounds("advanced-row").is_some());
    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().presses), 0);
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}
