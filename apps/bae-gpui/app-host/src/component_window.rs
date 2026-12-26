//! The window a component's interaction test opens.

use std::time::Duration;

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    appearance_preferences::{GpuiAppearance, GpuiAppearanceMode},
    theme::{AccentChoice, GpuiTheme, SurfaceTone},
};
use bae_gpui_bae_kit_views::{
    focus, shot_elements::Role, view_work_counter::ViewWorkCounter, Presentations,
};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_services::app_error_alert::AppErrorAlert;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, point, AppContext, Bounds, Context, Entity, EntityInputHandler, FocusHandle, IntoElement,
    Modifiers, MouseButton, ParentElement, Pixels, Point, Render, Styled, Subscription,
    VisualTestContext, Window, WindowAppearance, WindowHandle,
};

use crate::FakeApp;

/// Drags the picture at `tile` over the release editor's cover and holds it there, past the
/// distance that starts a drag.
pub fn drag_to_the_cover(visual: &mut VisualTestContext, tile: &'static str) {
    let tile = visual.debug_bounds(tile).expect("the picture shows");
    let cover = visual.debug_bounds("release-editor-cover").expect("the cover shows");
    visual.simulate_mouse_down(tile.center(), MouseButton::Left, Modifiers::none());
    visual.simulate_mouse_move(cover.center(), Some(MouseButton::Left), Modifiers::none());
}

/// Lets the dragged picture go over the release editor's cover.
pub fn drop_on_the_cover(visual: &mut VisualTestContext) {
    let cover = visual.debug_bounds("release-editor-cover").expect("the cover shows");
    visual.simulate_mouse_move(cover.center(), Some(MouseButton::Left), Modifiers::none());
    visual.simulate_mouse_up(cover.center(), MouseButton::Left, Modifiers::none());
}

/// Where the text field `field` paints a caret before the character at `at`.
pub fn painted_caret(
    window: &mut HarnessWindow,
    field: &Entity<impl EntityInputHandler>,
    at: usize,
) -> Bounds<Pixels> {
    window.visual.update(|window, cx| {
        field.update(cx, |field, cx| {
            field.selection_bounds_for_range(at..at, Bounds::default(), window, cx)[0]
        })
    })
}

/// The dark theme that component tests draw with, in `accent`.
pub fn dark_theme(accent: AccentChoice) -> GpuiTheme {
    GpuiTheme::resolve(
        GpuiAppearance { mode: GpuiAppearanceMode::Dark, accent, tone: SurfaceTone::Midnight },
        WindowAppearance::Dark,
    )
}

/// Whether the control that the window calls `label` takes input. A plain text with the same
/// words does not answer for the control.
pub fn enabled(window: &mut HarnessWindow, label: &str) -> bool {
    control_enabled(window, label, |_| true)
}

/// [`enabled`] for the control inside `area`, for a window that draws another control of the
/// same name outside it.
pub fn enabled_within(window: &mut HarnessWindow, label: &str, area: Bounds<Pixels>) -> bool {
    control_enabled(window, label, |bounds| area.contains(&bounds.center()))
}

fn control_enabled(
    window: &mut HarnessWindow,
    label: &str,
    here: impl Fn(Bounds<Pixels>) -> bool,
) -> bool {
    let control = window.painted_semantics().into_iter().find(|(semantics, bounds)| {
        semantics.role != Role::Text && semantics.label.as_deref() == Some(label) && here(*bounds)
    });
    control.unwrap_or_else(|| panic!("the window draws no control {label}")).0.enabled
}

/// Move the keyboard with Tab to the control that a screen reader names `label`.
pub fn tab_to(app: &mut FakeApp, window: &mut HarnessWindow, label: &str) {
    window.activate_accessibility();
    app.settle().unwrap();
    for _ in 0..window.read_in_order().len() {
        window.shortcut("tab");
        app.settle().unwrap();
        if window.focused_aria()["label"] == label {
            return;
        }
    }
    panic!("Tab does not reach {label}");
}

/// What each field with a value shows, as a screen reader reads them.
pub fn field_values(app: &mut FakeApp, window: &mut HarnessWindow) -> Vec<String> {
    window.activate_accessibility();
    app.settle().unwrap();
    let nodes = window.read_in_order();
    nodes.iter().filter_map(|node| node["aria"]["value"].as_str().map(str::to_owned)).collect()
}

/// A disabled control's node takes no click.
pub fn takes_clicks(node: &serde_json::Value) -> bool {
    node["aria"]["on_action"]
        .as_array()
        .is_some_and(|actions| actions.iter().any(|action| action == "Click"))
}

/// A point of the picture drawn at `picture` that is off its middle, so that a zoom about the
/// middle would move it.
pub fn off_middle(picture: Bounds<Pixels>) -> Point<Pixels> {
    picture.origin + point(picture.size.width * 0.4, picture.size.height * 0.4)
}

/// How far apart two places are, at most, along either axis.
pub fn apart(a: Point<Pixels>, b: Point<Pixels>) -> f32 {
    f32::from((a.x - b.x).abs()).max(f32::from((a.y - b.y).abs()))
}

/// The root of a window of one pane under the window's presentations.
pub struct PaneHost<Pane> {
    pub pane: Entity<Pane>,
    pub stack: Entity<Presentations>,
    pub root: FocusHandle,
    /// What the pane's services follow while the window lives.
    pub following: Vec<Subscription>,
}

impl<Pane: Render> Render for PaneHost<Pane> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let content =
            div().size_full().relative().child(self.pane.clone()).child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

/// An 800 by 600 window of one view, active and settled, on an empty device.
pub struct ComponentWindow<View: Render> {
    pub app: FakeApp,
    pub input: HarnessWindow,
    pub window: WindowHandle<View>,
}

impl<View: Render> ComponentWindow<View> {
    pub async fn open(
        build: impl FnOnce(&mut Window, &mut Context<View>) -> View + 'static,
    ) -> Self {
        Self::open_in(FakeApp::open(FakeBridgeHost::empty_device()).await, build).await
    }

    /// [`Self::open`] in an app whose fake core the test has taken answers from.
    pub async fn open_in(
        app: FakeApp,
        build: impl FnOnce(&mut Window, &mut Context<View>) -> View + 'static,
    ) -> Self {
        let opening = app.cx.update(|cx| {
            cx.open_window(Default::default(), move |window, cx| cx.new(|cx| build(window, cx)))
        });
        app.cx.run_until_parked();
        let window = opening.await.unwrap();
        let mut input = HarnessWindow::new(window.into(), &app.cx);
        input.visual.update(|window, _| window.activate_window());
        input.set_viewport();
        app.settle().unwrap();
        Self { app, input, window }
    }

    /// Send the person's input and hold the work it causes to a discrete input's budget.
    pub fn input(&mut self, label: &'static str, action: impl FnOnce(&mut HarnessWindow)) {
        self.counted(WorkBudget::discrete(label), action);
    }

    /// The value of the pop-up named `name`, as a screen reader reads it.
    pub fn popup_value(&mut self, name: &str) -> String {
        self.input.activate_accessibility();
        self.app.settle().unwrap();
        let node = self.input.accessible_node("ComboBox", name);
        node["aria"]["value"].as_str().expect("a pop-up has a value").to_owned()
    }

    /// Type `text` a key at a time, each character its own [`Self::input`].
    pub fn type_keys(&mut self, label: &'static str, text: &str) {
        for character in text.chars() {
            self.input(label, |window| window.type_text(&character.to_string()));
        }
    }

    /// Type `text` a key at a time with no budget, then let `pause` pass on the app's clock and
    /// settle.
    pub fn type_keys_then_pass(&mut self, text: &str, pause: Duration) {
        for character in text.chars() {
            self.input.type_text(&character.to_string());
        }
        self.app.cx.executor().advance_clock(pause);
        self.app.settle().unwrap();
    }

    /// [`FakeApp::counted`] for input to this window.
    pub fn counted(&mut self, budget: WorkBudget, action: impl FnOnce(&mut HarnessWindow)) {
        let input = &mut self.input;
        self.app.counted(budget, |_| action(input));
    }

    /// Change the view as its caller would, within a discrete input's budget.
    pub fn update(
        &mut self,
        label: &'static str,
        change: impl FnOnce(&mut View, &mut Window, &mut Context<View>),
    ) {
        let window = self.window;
        self.app.counted(WorkBudget::discrete(label), |app| {
            app.cx.update(|cx| window.update(cx, change)).unwrap();
        });
    }

    /// Move through the open menu with `moves`, then press Enter on the line
    /// they reach, which may draw once more for each of `answers`.
    pub fn press_in_menu(&mut self, moves: &str, answers: usize) {
        for key in moves.split(' ') {
            self.input("Move through the menu", |window| window.shortcut(key));
        }
        let budget = WorkBudget::discrete("Choose a menu line")
            .allow_draws(2 + answers, "GPUI draws the press, the release and each answer");
        self.counted(budget, |window| window.shortcut("enter"));
    }

    /// Whether the window draws the element `id`.
    pub fn shows(&mut self, id: &'static str) -> bool {
        self.input.visual.debug_bounds(id).is_some()
    }

    /// Whether `words` are painted anywhere in the window.
    pub fn paints(&mut self, words: &str) -> bool {
        self.times_painted(words) > 0
    }

    /// How many times `words` are painted in the window.
    pub fn times_painted(&mut self, words: &str) -> usize {
        let painted = self.input.painted_words().into_iter();
        // A block of text ties its last words together with a space that does not break.
        painted.filter(|painted| painted.replace('\u{a0}', " ") == words).count()
    }

    /// The arguments of each call `name` that the view's core received.
    pub fn calls(&self, name: &str) -> Vec<String> {
        self.app.host.line.arguments(name)
    }

    /// The error that `alert` shows in this window.
    pub fn shown_error(&self, alert: &Entity<AppErrorAlert>) -> Option<String> {
        let id = self.window.window_id();
        self.app.cx.read(|cx| alert.read(cx).shown_error(id).map(|error| error.line.clone()))
    }

    pub fn finish(mut self) {
        self.input.visual.update(|window, _| window.remove_window());
        self.app.finish();
    }
}
