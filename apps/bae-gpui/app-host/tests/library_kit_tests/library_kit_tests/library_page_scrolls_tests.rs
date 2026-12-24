use std::{cell::Cell, cell::RefCell, rc::Rc};

use bae_gpui_page_heading::{LibraryPageScrolls, PageScroll};
use bae_gpui_services::header_collapse::HeaderCollapse;
use gpui::{px, AppContext, Entity, TestAppContext};

use super::Browse;

/// The heading's collapse and the page's scroll views that move it.
struct Page {
    collapse: Rc<RefCell<HeaderCollapse>>,
    scrolls: Entity<LibraryPageScrolls>,
}

/// A view of the page that scrolls.
struct Scroller(PageScroll);

impl Page {
    fn new(cx: &mut TestAppContext) -> Self {
        let collapse = Rc::new(RefCell::new(HeaderCollapse::default()));
        let shared = collapse.clone();
        let scrolls = cx.new(|_| LibraryPageScrolls::new(shared));
        Self { collapse, scrolls }
    }

    /// A list, which leads as it appears.
    fn list(&self, offset: f32, cx: &mut TestAppContext) -> Entity<Scroller> {
        self.appear(offset, true, cx)
    }

    /// A pane beside a list.
    fn pane(&self, offset: f32, cx: &mut TestAppContext) -> Entity<Scroller> {
        self.appear(offset, false, cx)
    }

    fn appear(&self, offset: f32, leads: bool, cx: &mut TestAppContext) -> Entity<Scroller> {
        cx.new(|cx| Scroller(PageScroll::appeared(&self.scrolls, px(offset), leads, cx)))
    }

    fn collapse(&self) -> f32 {
        self.collapse.borrow().progress()
    }
}

fn moved(view: &Entity<Scroller>, offset: f32, cx: &mut TestAppContext) {
    view.update(cx, |view, cx| view.0.moved(px(offset), cx));
}

/// The page lets `view` go.
fn leave(view: Entity<Scroller>, cx: &mut TestAppContext) {
    drop(view);
    cx.update(|_| {});
}

#[gpui::test]
fn no_scroll_expands(cx: &mut TestAppContext) {
    let page = Page::new(cx);
    assert_eq!(page.collapse(), 0.);
    let list = page.list(800., cx);
    assert_eq!(page.collapse(), 1.);
    leave(list, cx);
    assert_eq!(page.collapse(), 0.);
}

#[gpui::test]
fn follows_the_leader(cx: &mut TestAppContext) {
    let page = Page::new(cx);
    let heard = Rc::new(Cell::new(0));
    let counted = heard.clone();
    let _observed = cx.update(|cx| {
        cx.observe(&page.scrolls, move |_, _| {
            counted.set(counted.get() + 1);
        })
    });
    let list = page.list(0., cx);
    moved(&list, 16., cx);
    assert_eq!((page.collapse(), heard.get()), (0.25, 1));
    moved(&list, 640., cx);
    moved(&list, 800., cx);
    // Past the collapse's end a scroll changes nothing that anyone hears of.
    assert_eq!((page.collapse(), heard.get()), (1., 2));
}

#[gpui::test]
fn kept_list_leads(cx: &mut TestAppContext) {
    let page = Page::new(cx);
    let _composers = page.list(0., cx);
    let _artists = page.list(300., cx);
    assert_eq!(page.collapse(), 1.);
}

#[gpui::test]
fn pane_leads_once_moved(cx: &mut TestAppContext) {
    let page = Page::new(cx);
    let list = page.list(800., cx);
    let detail = page.pane(0., cx);
    assert_eq!(page.collapse(), 1.);
    moved(&detail, 0., cx);
    assert_eq!(page.collapse(), 0.);
    moved(&list, 800., cx);
    assert_eq!(page.collapse(), 1.);
}

#[gpui::test]
fn leader_leaves(cx: &mut TestAppContext) {
    let page = Page::new(cx);
    let _list = page.list(800., cx);
    let detail = page.pane(0., cx);
    moved(&detail, 0., cx);
    leave(detail, cx);
    assert_eq!(page.collapse(), 1.);
}

#[gpui::test]
fn overscroll_is_clamped(cx: &mut TestAppContext) {
    let page = Page::new(cx);
    let list = page.list(0., cx);
    moved(&list, -40., cx);
    assert_eq!(page.collapse(), 0.);
    moved(&list, 2_100., cx);
    assert_eq!(page.collapse(), 1.);
}

#[gpui::test]
fn each_list_keeps_its_offset(cx: &mut TestAppContext) {
    let browse = Browse::new(&[], cx);
    let (artists, composers) = browse.session().read_with(cx, |session, _| {
        (session.artists_scroll().clone(), session.composers_scroll().clone())
    });
    artists.borrow_mut().offset = px(300.);
    assert_eq!(composers.borrow().offset, px(0.));
    assert_eq!(artists.borrow().offset, px(300.));
}
