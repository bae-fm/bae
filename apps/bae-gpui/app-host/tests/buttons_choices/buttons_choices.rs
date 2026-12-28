use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    appearance_preferences::GpuiAppearance,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        AccentChoice, GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiWindowTheme, ThemeOpacity,
    },
};
use bae_gpui_bae_kit_views::{
    choice_group::{Choice, ChoiceGroup},
    control::Control,
    focus, ring,
    view_work_counter::ViewWorkCounter,
    ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiAccentPicker, GpuiButton, GpuiCheckbox,
    GpuiPopUpButton, GpuiSwitch, Presentations,
};
use bae_gpui_components::{
    GpuiDisclosure, GpuiIconButton, GpuiPictureChoice, GpuiRadio, GpuiSegmentedControl,
    GpuiStepper, IconButtonLook, Segment,
};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, point, prelude::FluentBuilder, px, AnyElement, App, AppContext, Bounds, Context,
    FocusHandle, InteractiveElement, IntoElement, Modifiers, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, ParentElement, Pixels, Quad, Render, SharedString, Styled,
    TestAppContext, Window, WindowAppearance,
};

use crate::component_window::ComponentWindow;
use crate::painted_scene::{Painted, Painter};
use crate::{test_strings::strings_in, FakeApp};

mod control_edge_tests;
mod tab_tests;
mod theme_tests;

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
    let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
    let mut window =
        ComponentWindow::open(move |_, cx| BoxedButtonFixture { focus: cx.focus_handle(), theme })
            .await;

    let bounds = window.input.visual.debug_bounds("shuffle").unwrap();
    window.input("Hover over the boxed icon button", |input| {
        input.visual.simulate_mouse_move(bounds.center(), None, Modifiers::none())
    });

    let expected: gpui::Background = theme
        .surfaces()
        .control
        .blend(theme.color(GpuiThemeColor::TEXT_PRIMARY).opacity(0.15))
        .into();
    assert!(window.input.paints_fill(bounds, expected));
    window.finish();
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
    let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
    let mut window = ComponentWindow::open(move |window, cx| {
        let root = cx.focus_handle();
        root.focus(window, cx);
        OverlayButtonFixture { root, focus: cx.focus_handle(), theme }
    })
    .await;

    let bounds = window.input.visual.debug_bounds("options").unwrap();
    window.input("Tab to the overlay button", |input| input.shortcut("tab"));

    assert_a_round_ring(&mut window.input, bounds, theme);
    window.finish();
}

/// The window rings the round `control` with a circle that leaves its fill as it is.
fn assert_a_round_ring(input: &mut HarnessWindow, control: Bounds<Pixels>, theme: GpuiTheme) {
    let outlines = focus_rings(input, control, theme);
    assert!(!outlines.is_empty(), "a ring 3 points outside the control");
    input.visual.update(|window, _| {
        let scale = window.scale_factor();
        let radius = (control.dilate(px(3.)).size.width / 2.).scale(scale);
        for outline in outlines {
            assert!(outline.background.is_transparent(), "the ring leaves the control's fill");
            assert_eq!(outline.border_widths, gpui::Edges::all(px(3.).scale(scale)));
            assert_eq!(outline.corner_radii, gpui::Corners::all(radius), "the ring is a circle");
        }
    });
}

/// The quads the window paints 3 points outside `control`, where its focus ring goes. GPUI paints
/// a hollow quad as strips, each masked from the whole quad.
fn quads_around(input: &mut HarnessWindow, control: Bounds<Pixels>) -> Vec<Quad> {
    input.visual.update(|window, _| {
        let ring = control.dilate(px(3.)).scale(window.scale_factor());
        window.painted_quads().into_iter().filter(|quad| quad.bounds == ring).collect()
    })
}

/// [`quads_around`] in the focus ring's color, which leaves out a selection ring of the same size.
fn focus_rings(input: &mut HarnessWindow, control: Bounds<Pixels>, theme: GpuiTheme) -> Vec<Quad> {
    let color = gpui::Hsla::from(ring::focus_color(theme));
    let mut quads = quads_around(input, control);
    quads.retain(|quad| quad.border_color == color);
    quads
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
    let mut window = ComponentWindow::open(|_, cx| CheckboxFixture {
        focus: cx.focus_handle(),
        enabled: true,
        checked: false,
        activations: 0,
        theme: GpuiTheme::resolve(Default::default(), WindowAppearance::Light),
    })
    .await;
    let view = window.window;
    window.input("Check the checkbox", |input| input.click("group-by-artist"));
    assert!(window.app.cx.read(|cx| view.read(cx).unwrap().checked));
    assert_eq!(window.app.cx.read(|cx| view.read(cx).unwrap().activations), 1);
    let position = window.input.visual.debug_bounds("group-by-artist").unwrap().center();
    let release = WorkBudget::discrete("Release outside the checkbox")
        .allow_draws(3, "The pointer crosses the checkbox boundary during the drag");
    window.counted(release, |input| {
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
    });
    assert_eq!(window.app.cx.read(|cx| view.read(cx).unwrap().activations), 1);
    window.app.cx.update(|cx| {
        view.update(cx, |view, _, cx| {
            view.enabled = false;
            cx.notify();
        })
        .unwrap();
    });
    window.input("Press a disabled checkbox", |input| input.click("group-by-artist"));
    assert_eq!(window.app.cx.read(|cx| view.read(cx).unwrap().activations), 1);
    window.finish();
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
            GpuiButton::new(ButtonKind::Plain, ButtonSize::Regular, ButtonTone::Inherited).element(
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
        let strings = strings_in("en").into_entity(cx);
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

async fn open_choices(app: FakeApp, direction: TextDirection) -> ComponentWindow<ChoicesFixture> {
    ComponentWindow::open_in(app, move |window, cx| {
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
    .await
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
    let mut window = open_choices(app, TextDirection::LeftToRight).await;
    let view = window.window;
    let focus = WorkBudget::discrete("Move focus into choices and select the next enabled option")
        .allow_draws(4, "Tab and Right are separate inputs");
    window.counted(focus, |input| input.shortcut("tab right"));
    assert_eq!(window.app.cx.read(|cx| view.read(cx).unwrap().selected.clone()).as_ref(), "three");
    window.input("Press Space on the selected option", |input| input.press_space());
    assert_eq!(window.app.cx.read(|cx| view.read(cx).unwrap().changes), 1);

    window.app.cx.update(|cx| {
        view.update(cx, |view, _, cx| {
            view.reversed = true;
            cx.notify();
        })
        .unwrap();
    });
    let reader = WorkBudget::discrete("Activate the reader")
        .allow_draws(1, "GPUI draws its active accessibility tree");
    window.counted(reader, |input| input.activate_accessibility());
    let tree = window.input.tree();
    let nodes = tree["nodes"].as_object().unwrap();
    let selected = window.input.focused_aria();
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
    assert!(window.shows("three"));

    window.input.shortcut("tab");
    window.app.settle().unwrap();
    assert_eq!(window.input.focused_aria()["label"], "Count");
    window.input("Step down at the lower limit", |input| input.shortcut("down"));
    assert_eq!(window.app.cx.read(|cx| view.read(cx).unwrap().value), 1);
    assert_eq!(window.app.cx.read(|cx| view.read(cx).unwrap().steps), 0);
    window.app.cx.update(|cx| {
        view.update(cx, |view, _, cx| {
            view.value = 99;
            cx.notify();
        })
        .unwrap();
    });
    window.input("Step up at the upper limit", |input| input.shortcut("up"));
    assert_eq!(window.app.cx.read(|cx| view.read(cx).unwrap().value), 99);
    assert_eq!(window.app.cx.read(|cx| view.read(cx).unwrap().steps), 0);

    window.input("Step down from the upper limit", |input| input.shortcut("down"));
    assert_eq!(window.app.cx.read(|cx| view.read(cx).unwrap().value), 98);
    assert_eq!(window.app.cx.read(|cx| view.read(cx).unwrap().steps), 1);

    window.finish();
}

struct NamedGroupsFixture {
    root: FocusHandle,
}

impl NamedGroupsFixture {
    fn theme() -> GpuiTheme {
        let preferences = GpuiAppearance { accent: AccentChoice::Mint, ..Default::default() };
        GpuiTheme::resolve(preferences, WindowAppearance::Light)
    }

    async fn open() -> ComponentWindow<Self> {
        ComponentWindow::open(|window, cx| {
            let root = cx.focus_handle();
            root.focus(window, cx);
            Self { root }
        })
        .await
    }
}

impl Render for NamedGroupsFixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let strings = strings_in("en");
        let direction = TextDirection::translated(&strings);
        let theme = Self::theme();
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
            |_, choice, selected| GpuiRadio::row(&choice.label, None, selected, theme),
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
        let strings = strings.into_entity(cx);
        let swatches = GpuiAccentPicker::element(
            "accent",
            AccentChoice::Mint,
            theme,
            &strings,
            |_, _, _| {},
            window,
            cx,
        );
        let column = div().p_4().flex().flex_col().gap_4();
        ViewWorkCounter::root(
            focus::window_root(column, &self.root).child(radio).child(pictures).child(swatches),
            cx,
        )
    }
}

#[gpui::test]
async fn named_choice_groups_expose_one_selected_child(_cx: &mut TestAppContext) {
    let mut window = NamedGroupsFixture::open().await;
    let reader = WorkBudget::discrete("Activate the reader for the choice groups")
        .allow_draws(1, "GPUI draws its active accessibility tree");
    window.counted(reader, |input| input.activate_accessibility());

    let tree = window.input.tree();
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
        assert!(window.shows(id));
    }
    window.finish();
}

#[gpui::test]
async fn the_focused_swatchs_ring_is_a_circle(_cx: &mut TestAppContext) {
    let mut window = NamedGroupsFixture::open().await;
    let swatch = window.input.visual.debug_bounds("mint").unwrap();
    // The radio rows and the picture choice come before the swatches.
    for _ in 0..3 {
        window.input("Tab to the next choice group", |input| input.shortcut("tab"));
    }
    let theme = NamedGroupsFixture::theme();
    assert_a_round_ring(&mut window.input, swatch, theme);

    window.input("Tab out of the swatches", |input| input.shortcut("tab"));
    assert!(focus_rings(&mut window.input, swatch, theme).is_empty());
    window.finish();
}

#[gpui::test]
async fn horizontal_arrows_follow_right_to_left_choices(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let strings = strings_in("ar");
    app.cx.update(|cx| strings.set_layout_direction(cx));
    let mut window = open_choices(app, TextDirection::translated(&strings)).await;
    let start = window.input.visual.debug_bounds("one").unwrap().center();
    let next = window.input.visual.debug_bounds("three").unwrap().center();
    let end = window.input.visual.debug_bounds("four").unwrap().center();
    assert!(start.x > next.x && next.x > end.x);

    window.input.shortcut("tab");
    for (index, (key, expected)) in
        [("right", "four"), ("left", "one"), ("left", "three")].into_iter().enumerate()
    {
        window.input("Select a choice with a horizontal arrow", |input| input.shortcut(key));
        window.app.cx.read(|cx| {
            let view = window.window.read(cx).unwrap();
            assert_eq!(view.selected.as_ref(), expected);
            assert_eq!(view.changes, index + 1);
        });
    }
    window.finish();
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
    let mut window = open_choices(app, TextDirection::LeftToRight).await;
    let view = window.window;
    let track = window.input.visual.debug_bounds("restore").unwrap();
    let off = painted_switch_knob(&mut window.input);
    assert!(off.x < track.center().x);
    let mut on = off;
    window.input("Change the switch", |input| {
        input.visual.simulate_mouse_down(track.center(), MouseButton::Left, Modifiers::none());
        assert_eq!(painted_switch_knob(input), off);
        input.visual.simulate_mouse_up(track.center(), MouseButton::Left, Modifiers::none());
        on = painted_switch_knob(input);
    });
    assert!(on.x > track.center().x);
    assert_eq!(painted_switch_knob(&mut window.input), on);
    assert_eq!(window.app.cx.read(|cx| view.read(cx).unwrap().toggles), 1);

    window.input("Change the switch with Space", |input| {
        input.press_space();
        assert_eq!(painted_switch_knob(input), off);
    });
    assert_eq!(window.app.cx.read(|cx| view.read(cx).unwrap().toggles), 2);

    window.app.settle().unwrap();
    window.input.visual.update(|window, cx| assert_eq!(window.simulate_next_frame(cx), 0));
    WorkBudget::discrete("Leave the switch at rest")
        .allow_draws(0, "The switch has no motion to finish")
        .check(&window.app.take_work())
        .unwrap();
    assert_eq!(painted_switch_knob(&mut window.input), off);

    let reader = WorkBudget::discrete("Activate the reader for the switch")
        .allow_draws(1, "GPUI draws its active accessibility tree");
    window.counted(reader, |input| input.activate_accessibility());
    window.input("Click the named switch", |input| {
        input.click_accessible("Switch", "Restore on launch", "restore")
    });
    assert_eq!(painted_switch_knob(&mut window.input), on);
    assert_eq!(window.app.cx.read(|cx| view.read(cx).unwrap().toggles), 3);

    window.finish();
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
        let done =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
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
    let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
    let mut window = ComponentWindow::open(move |window, cx| {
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
    .await;
    window.input.shortcut("tab");

    window.input("Press Return on a section header", |input| input.shortcut("enter"));
    assert!(window.shows("advanced-row"));
    assert_eq!(window.app.cx.read(|cx| window.window.read(cx).unwrap().presses), 0);
    window.finish();
}
