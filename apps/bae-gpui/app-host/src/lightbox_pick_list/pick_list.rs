use std::{
    cell::{Cell, RefCell},
    ops::Range,
    rc::Rc,
};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    appearance_preferences::{GpuiAppearance, GpuiAppearanceMode},
    strings::Strings,
    theme::{AccentChoice, GpuiTheme, SurfaceTone},
};
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter};
use bae_gpui_components::{GpuiPickList, PickListContent};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, point, px, AppContext, Context, FocusHandle, Focusable, InteractiveElement, IntoElement,
    ParentElement, Pixels, Render, Styled, TestAppContext, Window, WindowAppearance, WindowHandle,
};

use crate::{test_strings::english, FakeApp};

const ROW: Pixels = px(40.);
/// The rows of `ROW` that fit in the 280 points the found rows draw before they scroll.
const ROWS_IN_VIEW: usize = 7;

struct PickWindow {
    root: FocusHandle,
    pick: GpuiPickList,
    found: usize,
    /// The found rows built since the last take.
    built: Rc<RefCell<Vec<usize>>>,
    /// The last rows the list said are in view.
    in_view: Rc<RefCell<Range<usize>>>,
    strings: Strings,
    theme: GpuiTheme,
}

impl Render for PickWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(debug_assertions)]
        ViewWorkCounter::render(window, cx);
        let (built, in_view) = (self.built.clone(), self.in_view.clone());
        let content = PickListContent {
            picked: Vec::new(),
            suggested: Vec::new(),
            found: self.found,
            found_row: Box::new(move |row, _, _| {
                built.borrow_mut().push(row);
                div()
                    .debug_selector(move || format!("found-{row}"))
                    .h(ROW)
                    .child(format!("Result {row}"))
                    .into_any_element()
            }),
            found_in_view: Rc::new(move |rows, _| *in_view.borrow_mut() = rows),
            note: None,
            add: Some("Add Mara as a new one".into()),
        };
        ViewWorkCounter::root(
            focus::window_root(div(), &self.root).child(self.pick.element(
                content,
                &self.strings,
                self.theme,
                cx,
            )),
            cx,
        )
    }
}

struct Fixture {
    app: FakeApp,
    input: HarnessWindow,
    window: WindowHandle<PickWindow>,
    counter: ViewWorkCounter,
    added: Rc<Cell<usize>>,
    built: Rc<RefCell<Vec<usize>>>,
    in_view: Rc<RefCell<Range<usize>>>,
}

impl Fixture {
    async fn open(found: usize) -> Self {
        let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let theme = GpuiTheme::resolve(
            GpuiAppearance {
                mode: GpuiAppearanceMode::Dark,
                accent: AccentChoice::Mint,
                tone: SurfaceTone::Midnight,
            },
            WindowAppearance::Dark,
        );
        let added = Rc::new(Cell::new(0));
        let built = Rc::<RefCell<Vec<usize>>>::default();
        let in_view = Rc::new(RefCell::new(0..0));
        let (counter, opening) = app.cx.update(|cx| {
            let counter = ViewWorkCounter::install(cx);
            let (added, built, in_view) = (added.clone(), built.clone(), in_view.clone());
            let opening = cx.open_window(Default::default(), move |window, cx| {
                cx.new(|cx| {
                    let pick = GpuiPickList::new(
                        "Find a thing, or type a new name".into(),
                        "Thing".into(),
                        move |_, _| added.set(added.get() + 1),
                        theme,
                        window,
                        cx,
                    );
                    pick.query.update(cx, |editor, _| editor.freeze_caret());
                    pick.query.focus_handle(cx).focus(window, cx);
                    PickWindow {
                        root: cx.focus_handle(),
                        pick,
                        found,
                        built,
                        in_view,
                        strings: english(),
                        theme,
                    }
                })
            });
            (counter, opening)
        });
        app.cx.run_until_parked();
        let window = opening.await.unwrap();
        let mut input = HarnessWindow::new(window.into(), &app.cx);
        input.visual.update(|window, _| window.activate_window());
        input.set_viewport();
        app.settle().unwrap();
        Self { app, input, window, counter, added, built, in_view }
    }

    fn input(&mut self, label: &'static str, action: impl FnOnce(&mut HarnessWindow)) {
        self.counter.take();
        action(&mut self.input);
        self.app.settle().unwrap();
        WorkBudget::discrete(label).check(&self.counter.take()).unwrap();
    }

    fn find(&mut self, found: usize) {
        self.counter.take();
        self.app
            .cx
            .update(|cx| {
                self.window.update(cx, |view, _, cx| {
                    view.found = found;
                    cx.notify();
                })
            })
            .unwrap();
        self.app.settle().unwrap();
        WorkBudget::discrete("Show the found rows").check(&self.counter.take()).unwrap();
    }

    /// How tall the found rows draw: from the first row to the Add row, less the space over it.
    fn found_height(&mut self) -> Pixels {
        let first = self.input.visual.debug_bounds("found-0").expect("the first row is drawn");
        let add = self.input.visual.debug_bounds("pick-list-add").expect("the Add row is drawn");
        add.origin.y - first.origin.y - px(8.)
    }

    fn finish(mut self) {
        self.input.visual.update(|window, _| window.remove_window());
        self.app.finish();
    }
}

#[gpui::test]
async fn long_result_list_builds_only_the_rows_near_view(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open(200).await;
    assert_eq!(*fixture.in_view.borrow(), 0..ROWS_IN_VIEW);
    assert_eq!(fixture.found_height(), px(280.));
    // The list lays out its own height again beyond what shows, to size itself.
    let farthest = fixture.built.borrow().iter().copied().max().unwrap();
    assert!(farthest <= ROWS_IN_VIEW * 2, "built row {farthest} of 200");
    fixture.built.borrow_mut().clear();
    let over_rows = fixture.input.visual.debug_bounds("found-2").unwrap().center();
    fixture.input("Scroll the found rows", |window| window.wheel(over_rows, point(0., -20.)));
    let in_view = fixture.in_view.borrow().clone();
    assert!(in_view.start > 0, "the rows in view moved: {in_view:?}");
    let farthest = fixture.built.borrow().iter().copied().max().unwrap();
    assert!(farthest <= in_view.end + ROWS_IN_VIEW, "built row {farthest} showing {in_view:?}");
    fixture.finish();
}

#[gpui::test]
async fn found_rows_take_their_height_up_to_280_points(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open(2).await;
    assert_eq!(fixture.found_height(), ROW * 2.);
    assert_eq!(*fixture.in_view.borrow(), 0..2);
    fixture.find(200);
    assert_eq!(fixture.found_height(), px(280.));
    fixture.find(1);
    assert_eq!(fixture.found_height(), ROW);
    fixture.find(0);
    fixture.find(3);
    assert_eq!(fixture.found_height(), ROW * 3.);
    fixture.finish();
}

#[gpui::test]
async fn return_and_the_add_row_both_add(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open(2).await;
    fixture.input("Type a letter", |window| window.type_text("M"));
    fixture.input("Press Return", |window| window.shortcut("enter"));
    assert_eq!(fixture.added.get(), 1);
    fixture.input("Click the Add row", |window| window.click("pick-list-add"));
    assert_eq!(fixture.added.get(), 2);
    let typed = fixture
        .app
        .cx
        .read(|cx| fixture.window.read(cx).unwrap().pick.query.read(cx).text().to_owned());
    assert_eq!(typed, "M", "adding leaves what the person typed");
    fixture.finish();
}
