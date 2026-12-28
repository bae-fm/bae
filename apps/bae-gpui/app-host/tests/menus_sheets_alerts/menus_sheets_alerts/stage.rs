//! A window that opens things, which the menu and layer tests drive.

use std::rc::Rc;

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::theme::GpuiTheme;
use bae_gpui_bae_kit_views::{
    control::Control, focus, view_work_counter::ViewWorkCounter, AnchorBounds, ButtonAction,
    ButtonKind, ButtonSize, ButtonTone, ContextMenu, GpuiButton, GpuiMenuItem, MenuEntry, MenuKind,
    MenuPlacement, MenuRequest, PresentationId, Presentations,
};
use gpui::{
    div, px, Context, Entity, FocusHandle, InteractiveElement, IntoElement, Modifiers,
    ParentElement, Pixels, Point, Render, Styled, Window,
};

use crate::layer_window::LayerWindow;

pub(super) type Answers = Rc<std::cell::RefCell<Vec<String>>>;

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
    /// Whether the button after the opener is the window's default button.
    pub(super) next_is_default: bool,
    pub(super) answers: Answers,
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = GpuiTheme::resolve(Default::default(), window.appearance());
        let button = |id: &'static str, label: &'static str, focus: &FocusHandle, action| {
            let answers = self.answers.clone();
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new(id, label, focus),
                    theme,
                    action,
                    move |_, _| answers.borrow_mut().push(id.to_owned()),
                    cx,
                )
        };
        let opener =
            self.has_opener.then(|| button("opener", "Options", &self.opener, ButtonAction::Press));
        let next_action =
            if self.next_is_default { ButtonAction::Default } else { ButtonAction::Press };
        let next = button("next", "Next", &self.next, next_action);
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
    pub(super) layers: LayerWindow<Stage>,
    pub(super) answers: Answers,
}

impl Fixture {
    pub(super) async fn open() -> Self {
        Self::open_in("en-US").await
    }

    /// A window whose layers read in `language`.
    pub(super) async fn open_in(language: &'static str) -> Self {
        Self::open_asking(language, |_, _, _| {}).await
    }

    /// [`Self::open_in`], whose view runs `ask` while the window is being built.
    pub(super) async fn open_asking(
        language: &'static str,
        ask: impl FnOnce(&Stage, &mut Window, &mut Context<Stage>) + 'static,
    ) -> Self {
        let answers = Answers::default();
        let seen = answers.clone();
        let layers = LayerWindow::open(language, move |parts, window, cx| {
            let opener = cx.focus_handle();
            window.focus(&opener, cx);
            let stage = Stage {
                root: parts.root,
                stack: parts.stack,
                opener,
                next: cx.focus_handle(),
                row: cx.focus_handle(),
                row_anchor: AnchorBounds::default(),
                has_row: true,
                has_opener: true,
                next_is_default: false,
                answers: seen,
            };
            ask(&stage, window, cx);
            stage
        })
        .await;
        Self { layers, answers }
    }

    pub(super) fn settle(&mut self) {
        self.layers.component.app.settle().unwrap();
    }

    /// Run `input` and check the draws it took against the limit for one input.
    pub(super) fn input(&mut self, name: &'static str, input: impl FnOnce(&mut HarnessWindow)) {
        let why = "GPUI draws the press, the release and the answer";
        self.layers.input(name, 3, why, input);
    }

    pub(super) fn update<R>(
        &mut self,
        update: impl FnOnce(&mut Stage, &mut Window, &mut Context<Stage>) -> R,
    ) -> R {
        let stage = self.layers.view.clone();
        let result = self
            .layers
            .component
            .input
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
        self.layers
            .component
            .input
            .visual
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("nothing is drawn as {selector}"))
    }

    pub(super) fn click_at(&mut self, position: Point<Pixels>) {
        self.layers.component.input.visual.simulate_click(position, Modifiers::none());
        self.settle();
    }

    pub(super) fn keys(&mut self, keys: &str) {
        self.layers.component.input.shortcut(keys);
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
        if !self.layers.component.input.visual.update(|window, _| window.is_a11y_active()) {
            self.layers.component.input.activate_accessibility();
            self.settle();
        }
        let tree = self.layers.component.input.tree();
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

    pub(super) fn finish(self) {
        self.layers.close();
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
