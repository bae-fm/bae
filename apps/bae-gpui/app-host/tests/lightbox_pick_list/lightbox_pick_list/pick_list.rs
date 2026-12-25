use std::{
    cell::{Cell, RefCell},
    ops::{Deref, DerefMut, Range},
    rc::Rc,
};

use bae_gpui_bae_kit::{
    strings::Strings,
    theme::{AccentChoice, GpuiTheme, GpuiWindowTheme},
};
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter};
use bae_gpui_components::{GpuiPickList, PickListContent};
use gpui::{
    div, point, px, AppContext, Context, FocusHandle, Focusable, InteractiveElement, IntoElement,
    ParentElement, Pixels, Render, Styled, TestAppContext, Window,
};

use crate::{
    component_window::{dark_theme, ComponentWindow},
    test_strings::english,
};

const ROW: Pixels = px(40.);
/// The rows of `ROW` that fit in the 280 points the found rows draw before they scroll.
const ROWS_IN_VIEW: usize = 7;

struct PickWindow {
    root: FocusHandle,
    pick: GpuiPickList,
    /// The found rows, each named by a number of its own.
    rows: Rc<Vec<usize>>,
    /// The found rows built since the last take.
    built: Rc<RefCell<Vec<usize>>>,
    /// The last rows the list said are in view.
    in_view: Rc<RefCell<Range<usize>>>,
    strings: Strings,
    theme: GpuiTheme,
}

impl Render for PickWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let (rows, built, in_view) = (self.rows.clone(), self.built.clone(), self.in_view.clone());
        let content = PickListContent {
            picked: Vec::new(),
            suggested: Vec::new(),
            found_row: Box::new(move |index, _, _| {
                built.borrow_mut().push(index);
                let row = rows[index];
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
    base: ComponentWindow<PickWindow>,
    added: Rc<Cell<usize>>,
    built: Rc<RefCell<Vec<usize>>>,
    in_view: Rc<RefCell<Range<usize>>>,
}

impl Deref for Fixture {
    type Target = ComponentWindow<PickWindow>;

    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

impl DerefMut for Fixture {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.base
    }
}

impl Fixture {
    async fn open(found: usize) -> Self {
        let theme = dark_theme(AccentChoice::Mint);
        let added = Rc::new(Cell::new(0));
        let built = Rc::<RefCell<Vec<usize>>>::default();
        let in_view = Rc::new(RefCell::new(0..0));
        let base = {
            let (added, built, in_view) = (added.clone(), built.clone(), in_view.clone());
            ComponentWindow::open(move |window, cx| {
                let pick = GpuiPickList::new(
                    "Find a thing, or type a new name".into(),
                    "Thing".into(),
                    move |_, _| added.set(added.get() + 1),
                    cx.new(|_| english()),
                    GpuiWindowTheme::fixed(theme, cx),
                    window,
                    cx,
                );
                pick.found.reset(found);
                pick.query.update(cx, |editor, _| editor.freeze_caret());
                pick.query.focus_handle(cx).focus(window, cx);
                PickWindow {
                    root: cx.focus_handle(),
                    pick,
                    rows: Rc::new((0..found).collect()),
                    built,
                    in_view,
                    strings: english(),
                    theme,
                }
            })
            .await
        };
        Self { base, added, built, in_view }
    }

    /// Rows leave and arrive where `old` is, as when a search's results change.
    fn splice(&mut self, old: Range<usize>, new: Range<usize>) {
        self.update("Change the found rows", move |view, _, cx| {
            view.pick.found.splice(old.clone(), new.len());
            Rc::make_mut(&mut view.rows).splice(old, new);
            cx.notify();
        });
    }

    /// The results of a new search replace the rows.
    fn search(&mut self, rows: Range<usize>) {
        self.update("Show a new search's rows", move |view, _, cx| {
            view.pick.found.reset(rows.len());
            view.rows = Rc::new(rows.collect());
            cx.notify();
        });
    }

    fn scroll(&mut self) {
        let over_rows = self.input.visual.debug_bounds("found-2").unwrap().center();
        self.input("Scroll the found rows", |window| window.wheel(over_rows, point(0., -20.)));
    }

    fn row_top(&mut self, row: usize) -> Pixels {
        let id = format!("found-{row}").leak();
        self.input.visual.debug_bounds(id).expect("the row is drawn").origin.y
    }

    /// How tall the found rows draw: from the first row to the Add row, less the space over it.
    fn found_height(&mut self) -> Pixels {
        let first = self.row_top(0);
        let add = self.input.visual.debug_bounds("pick-list-add").expect("the Add row is drawn");
        add.origin.y - first - px(8.)
    }

    fn typed(&self) -> String {
        self.app.cx.read(|cx| self.window.read(cx).unwrap().pick.query.read(cx).text().to_owned())
    }

    fn finish(self) {
        self.base.finish();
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
    fixture.scroll();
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
    fixture.splice(2..2, 2..200);
    assert_eq!(fixture.found_height(), px(280.));
    fixture.splice(1..200, 0..0);
    assert_eq!(fixture.found_height(), ROW);
    fixture.splice(0..1, 0..0);
    fixture.splice(0..0, 0..3);
    assert_eq!(fixture.found_height(), ROW * 3.);
    fixture.finish();
}

#[gpui::test]
async fn a_row_added_above_keeps_the_rows_in_view_still(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open(200).await;
    fixture.scroll();
    let first = fixture.in_view.borrow().start;
    let before = fixture.row_top(first);
    fixture.splice(0..0, 200..201);
    assert_eq!(fixture.row_top(first), before);
    assert_eq!(fixture.in_view.borrow().start, first + 1);
    fixture.finish();
}

#[gpui::test]
async fn a_new_search_shows_from_its_first_row(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open(200).await;
    let top = fixture.row_top(0);
    fixture.scroll();
    fixture.search(200..400);
    assert_eq!(fixture.row_top(200), top);
    assert_eq!(*fixture.in_view.borrow(), 0..ROWS_IN_VIEW);
    fixture.finish();
}

#[gpui::test]
async fn return_adds(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open(2).await;
    fixture.input("Type a letter", |window| window.type_text("M"));
    fixture.input("Press Return", |window| window.shortcut("enter"));
    assert_eq!(fixture.added.get(), 1);
    assert_eq!(fixture.typed(), "M", "adding leaves what the person typed");
    fixture.finish();
}

#[gpui::test]
async fn the_add_row_adds(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open(2).await;
    fixture.input("Type a letter", |window| window.type_text("M"));
    fixture.input("Click the Add row", |window| window.click("pick-list-add"));
    assert_eq!(fixture.added.get(), 1);
    assert_eq!(fixture.typed(), "M", "adding leaves what the person typed");
    fixture.finish();
}
