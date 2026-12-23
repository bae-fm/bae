//! A window that opens things, which the menu and layer tests drive.

use std::rc::Rc;

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    strings::{LocalePreferences, MessageBugs, Strings},
    theme::{GpuiTheme, GpuiWindowTheme},
};
use bae_gpui_bae_kit_views::{
    control::Control, focus, view_work_counter::ViewWorkCounter, AnchorBounds, ButtonAction,
    ContextMenu, GpuiButton, GpuiMenuItem, MenuEntry, MenuKind, MenuPlacement, MenuRequest,
    PresentationId, Presentations,
};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, px, AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, ParentElement, Pixels, Point, Render, Styled,
    Window,
};

use crate::FakeApp;

pub(super) type Answers = Rc<std::cell::RefCell<Vec<String>>>;

/// Press and release Space, which is what presses a focused button.
pub(super) fn press_space(window: &mut HarnessWindow) {
    let keystroke = Keystroke::parse("space").unwrap();
    window.visual.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    window.visual.simulate_event(KeyUpEvent { keystroke });
}

/// The app's strings in `language`, which fail the test on a message bug.
pub(super) fn strings_in(language: &str) -> Strings {
    let languages = vec![language.into()];
    Strings::new(
        LocalePreferences { languages, ..Default::default() }.resolve(),
        MessageBugs::new(|message| panic!("{message}")),
    )
}

/// A disabled control's node takes no click.
pub(super) fn takes_clicks(node: &serde_json::Value) -> bool {
    node["aria"]["on_action"]
        .as_array()
        .is_some_and(|actions| actions.iter().any(|action| action == "Click"))
}

/// A window with a control that opens things, the one after it, and a row with
/// a menu of its own.
pub(super) struct Stage {
    root: FocusHandle,
    pub(super) stack: Entity<Presentations>,
    pub(super) opener: FocusHandle,
    pub(super) next: FocusHandle,
    pub(super) row: FocusHandle,
    row_anchor: AnchorBounds,
    pub(super) has_row: bool,
    pub(super) has_opener: bool,
    pub(super) answers: Answers,
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(debug_assertions)]
        ViewWorkCounter::render(window, cx);
        let theme = GpuiTheme::resolve(Default::default(), window.appearance());
        let button = |id: &'static str, label: &'static str, focus: &FocusHandle| {
            let answers = self.answers.clone();
            GpuiButton::default().element(
                Control::new(id, label, focus),
                theme,
                ButtonAction::Press,
                move |_, _| answers.borrow_mut().push(id.to_owned()),
                cx,
            )
        };
        let opener = self.has_opener.then(|| button("opener", "Options", &self.opener));
        let next = button("next", "Next", &self.next);
        let row = self.has_row.then(|| {
            let answers = self.answers.clone();
            let menu = ContextMenu {
                stack: self.stack.clone(),
                focus: self.row.clone().tab_stop(true),
                anchor: self.row_anchor.clone(),
                entries: Rc::new(move |_| vec![answering("Play", &answers)]),
            };
            menu.attach(
                div()
                    .id("row")
                    .debug_selector(|| "row".into())
                    .track_focus(&self.row.clone().tab_stop(true))
                    .relative()
                    .w(px(200.))
                    .h(px(24.))
                    .child(self.row_anchor.record()),
            )
        });
        let content = div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .items_start()
            .children(opener)
            .child(next)
            .children(row)
            .child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

pub(super) struct Fixture {
    pub(super) stage: Entity<Stage>,
    pub(super) window: HarnessWindow,
    pub(super) counter: ViewWorkCounter,
    pub(super) answers: Answers,
    pub(super) app: FakeApp,
}

impl Fixture {
    pub(super) async fn open() -> Self {
        Self::open_in("en-US").await
    }

    /// A window whose layers read in `language`.
    pub(super) async fn open_in(language: &'static str) -> Self {
        let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let answers = Answers::default();
        let seen = answers.clone();
        let (counter, opening) = app.cx.update(|cx| {
            focus::bind_keys(cx);
            let counter = ViewWorkCounter::install(cx);
            let opening = cx.open_window(Default::default(), move |window, cx| {
                cx.new(|cx| {
                    let theme = GpuiTheme::resolve(Default::default(), window.appearance());
                    let theme = GpuiWindowTheme::fixed(theme, cx);
                    let strings = cx.new(|_| strings_in(language));
                    let root = cx.focus_handle();
                    let stack = cx.new(|cx| {
                        Presentations::new(root.clone(), theme, strings, true, window, cx)
                    });
                    let opener = cx.focus_handle();
                    window.focus(&opener, cx);
                    Stage {
                        root,
                        stack,
                        opener,
                        next: cx.focus_handle(),
                        row: cx.focus_handle(),
                        row_anchor: AnchorBounds::default(),
                        has_row: true,
                        has_opener: true,
                        answers: seen,
                    }
                })
            });
            (counter, opening)
        });
        app.cx.run_until_parked();
        let handle = opening.await.unwrap();
        let stage = app
            .cx
            .update(|cx| handle.update(cx, |_, _, cx| cx.entity()))
            .expect("the window is open");
        let mut window = HarnessWindow::new(handle.into(), &app.cx);
        window.set_viewport();
        window.visual.update(|window, _| window.activate_window());
        app.settle().unwrap();
        counter.take();
        Self { stage, window, counter, answers, app }
    }

    pub(super) fn settle(&mut self) {
        self.app.settle().unwrap();
    }

    /// Run `input` and check the draws it took against the limit for one input.
    pub(super) fn input(&mut self, name: &'static str, input: impl FnOnce(&mut HarnessWindow)) {
        self.settle();
        self.counter.take();
        input(&mut self.window);
        self.settle();
        WorkBudget::discrete(name)
            .allow_draws(3, "GPUI draws the press, the release and the answer")
            .check(&self.counter.take())
            .unwrap();
    }

    pub(super) fn update<R>(
        &mut self,
        update: impl FnOnce(&mut Stage, &mut Window, &mut Context<Stage>) -> R,
    ) -> R {
        let stage = self.stage.clone();
        let result = self
            .window
            .visual
            .update(|window, cx| stage.update(cx, |stage, cx| update(stage, window, cx)));
        self.settle();
        result
    }

    pub(super) fn menu(
        &mut self,
        entries: Vec<MenuEntry>,
        placement: MenuPlacement,
    ) -> PresentationId {
        let request = MenuRequest { entries, kind: MenuKind::Menu, placement, highlighted: None };
        self.update(|stage, window, cx| {
            stage.stack.update(cx, |stack, cx| stack.open_menu(request, window, cx))
        })
        .expect("the menu opens")
    }

    pub(super) fn menu_under_opener(&mut self, entries: Vec<MenuEntry>) -> PresentationId {
        let under = self.bounds("opener");
        self.menu(entries, MenuPlacement::Below(under))
    }

    pub(super) fn is_open(&mut self, id: PresentationId) -> bool {
        self.update(|stage, _, cx| stage.stack.read(cx).is_open(id))
    }

    pub(super) fn bounds(&mut self, selector: &'static str) -> gpui::Bounds<Pixels> {
        self.window
            .visual
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("nothing is drawn as {selector}"))
    }

    pub(super) fn click_at(&mut self, position: Point<Pixels>) {
        self.window.visual.simulate_click(position, Modifiers::none());
        self.settle();
    }

    pub(super) fn keys(&mut self, keys: &str) {
        self.window.shortcut(keys);
        self.settle();
    }

    pub(super) fn answers(&self) -> Vec<String> {
        self.answers.borrow().clone()
    }

    pub(super) fn opener_is_focused(&mut self) -> bool {
        self.update(|stage, window, _| stage.opener.is_focused(window))
    }

    /// The accessibility node of `role` named `label`.
    pub(super) fn node(&mut self, role: &str, label: &str) -> Option<serde_json::Value> {
        if !self.window.visual.update(|window, _| window.is_a11y_active()) {
            self.window.activate_accessibility();
            self.settle();
        }
        let tree = self.window.tree();
        tree["nodes"]
            .as_object()
            .expect("GPUI reports nodes")
            .values()
            .find(|node| node["aria"]["role"] == role && node["aria"]["label"] == label)
            .cloned()
    }

    pub(super) fn highlighted(&mut self, label: &str) -> bool {
        let node = self.node("MenuItemRadio", label).expect("the line is in the tree");
        node["aria"]["selected"] == true
    }

    pub(super) fn finish(mut self) {
        self.window.visual.update(|window, _| window.remove_window());
        self.app.finish();
    }
}

pub(super) fn answering(title: &str, answers: &Answers) -> MenuEntry {
    let answers = answers.clone();
    let name = title.to_owned();
    MenuEntry::Item(GpuiMenuItem::new(title.to_owned(), move |_, _| {
        answers.borrow_mut().push(name.clone())
    }))
}

pub(super) fn lines(count: usize, answers: &Answers) -> Vec<MenuEntry> {
    (0..count).map(|line| answering(&format!("Line {line}"), answers)).collect()
}
