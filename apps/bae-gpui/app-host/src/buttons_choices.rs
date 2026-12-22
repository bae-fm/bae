use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    appearance_preferences::{GpuiAppearance, GpuiAppearanceMode},
    strings::{LocalePreferences, MessageBugs, Strings},
    text,
    text_direction::TextDirection,
    theme::{AccentChoice, GpuiTheme, GpuiThemeColor, GpuiThemeIcon, SurfaceTone, ThemeOpacity},
};
use bae_gpui_bae_kit_views::{
    choice_group::{Choice, ChoiceGroup},
    control::Control,
    focus,
    view_work_counter::ViewWorkCounter,
    ButtonAction, GpuiButton, GpuiCheckbox, GpuiSwitch,
};
use bae_gpui_components::{
    GpuiIconButton, GpuiSegmentedControl, GpuiStepper, IconButtonLook, Segment,
};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, point, px, AppContext, Context, FocusHandle, IntoElement, Modifiers, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Render, SharedString, Styled,
    TestAppContext, Window, WindowAppearance,
};

use crate::FakeApp;

struct BoxedButtonFixture {
    focus: FocusHandle,
    theme: GpuiTheme,
}

impl Render for BoxedButtonFixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(debug_assertions)]
        ViewWorkCounter::render(window, cx);
        let button = GpuiIconButton {
            control: Control::new("shuffle", "Shuffle", &self.focus),
            icon: "shuffle.svg",
            icon_size: GpuiThemeIcon::LARGE,
            help: None,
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
    input.visual.update(|window, _| {
        assert!(window.painted_quads().iter().any(|quad| {
            quad.bounds == bounds.scale(window.scale_factor()) && quad.background == expected
        }));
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
        #[cfg(debug_assertions)]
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

#[test]
fn disabled_checkbox_dims_to_off() {
    assert_eq!(GpuiCheckbox::disabled_opacity(), ThemeOpacity::OFF);
}

#[test]
fn disabled_dims_to_off() {
    assert_eq!(GpuiButton::disabled_opacity(), ThemeOpacity::OFF);
}

fn translated(language: &str) -> Strings {
    Strings::new(
        LocalePreferences { languages: vec![language.into()], ..Default::default() }.resolve(),
        MessageBugs::new(|message| panic!("{message}")),
    )
}

#[test]
fn no_fixed_direction_chevrons() {
    assert_eq!(TextDirection::translated(&translated("en")).back_symbol(), "chevron_left.svg");
    assert_eq!(TextDirection::translated(&translated("ar")).back_symbol(), "chevron_right.svg");
    assert_eq!(TextDirection::translated(&translated("he")).back_symbol(), "chevron_right.svg");
}

#[test]
fn arrow_message_turns_for_right_to_left() {
    for language in ["ar", "he"] {
        assert_eq!(text!(translated(language), Localizable, "%@ → %@", "1", "2"), "1 ← 2");
    }
    assert_eq!(text!(translated("fr"), Localizable, "%@ → %@", "1", "2"), "1 → 2");
}

#[test]
fn checked_box_takes_the_accent() {
    for accent in [AccentChoice::Orchid, AccentChoice::Mint] {
        let theme = GpuiTheme::resolve(
            GpuiAppearance { accent, ..Default::default() },
            WindowAppearance::Light,
        );
        assert_eq!(theme.accent_colors().fill, accent.colors().fill);
    }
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
    selected: SharedString,
    reversed: bool,
    value: i32,
    on: bool,
    changes: usize,
}

impl Render for ChoicesFixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(debug_assertions)]
        ViewWorkCounter::render(window, cx);
        let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
        let mut segments = vec![
            Segment { choice: Choice::new("one", "One"), icon: None },
            Segment { choice: Choice { enabled: false, ..Choice::new("two", "Two") }, icon: None },
            Segment { choice: Choice::new("three", "Three"), icon: None },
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
                direction: TextDirection::LeftToRight,
                theme,
            },
            segments,
            fills_width: false,
        }
        .element(choose, window, cx);
        let step = cx.listener(|view, count: &i32, _, cx| {
            view.value = *count;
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

#[gpui::test]
async fn arrows_keep_choice_focus_after_reordering(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (counter, opening) = app.cx.update(|cx| {
        let counter = ViewWorkCounter::install(cx);
        let opening = cx.open_window(Default::default(), |window, cx| {
            cx.new(|cx| {
                let root = cx.focus_handle();
                window.focus(&root, cx);
                ChoicesFixture {
                    root,
                    stepper: cx.focus_handle(),
                    switch: cx.focus_handle(),
                    selected: "one".into(),
                    reversed: false,
                    value: 1,
                    on: false,
                    changes: 0,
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
    counter.take();
    input.shortcut("tab right");
    app.settle().unwrap();
    WorkBudget::discrete("Move focus into choices and select the next enabled option")
        .allow_draws(4, "Tab and Right are separate inputs")
        .check(&counter.take())
        .unwrap();
    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().selected.clone()).as_ref(), "three");
    input.shortcut("space");
    app.settle().unwrap();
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
    let selected = &nodes[tree["gpui_focus"].as_str().unwrap()]["aria"];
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

    input.shortcut("tab down");
    app.settle().unwrap();
    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().value), 1);
    app.cx.update(|cx| {
        window
            .update(cx, |view, _, cx| {
                view.value = 99;
                cx.notify();
            })
            .unwrap();
    });
    app.settle().unwrap();
    input.shortcut("up");
    app.settle().unwrap();
    assert_eq!(app.cx.read(|cx| window.read(cx).unwrap().value), 99);

    counter.take();
    input.click_accessible("Switch", "Restore on launch", "restore");
    app.settle().unwrap();
    WorkBudget::discrete("Change the switch").check(&counter.take()).unwrap();
    assert!(app.cx.read(|cx| window.read(cx).unwrap().on));
    app.settle().unwrap();
    WorkBudget::discrete("Leave the switch at rest")
        .allow_draws(0, "The switch has no motion to finish")
        .check(&counter.take())
        .unwrap();
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}
