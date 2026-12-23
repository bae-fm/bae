use std::{cell::RefCell, rc::Rc};

use bae_gpui_services::header_collapse::HeaderCollapse;
use gpui::{App, Context, Entity, EntityId, Pixels, Subscription};

/// The scroll views of the Library's page, which the heading over the page follows: the heading
/// collapses as far as the scroll view that leads stands from its top, and is expanded over a page
/// with none. The scroll view the person moved last leads, and so does a view's list as it
/// appears at the scroll it keeps. A pane that appears beside it, such as a detail, leads once it
/// moves. Observers of this hear of each change of the collapse.
pub struct LibraryPageScrolls {
    collapse: Rc<RefCell<HeaderCollapse>>,
    /// Each scrolling view on the page and how far it stands from its top, the leader first.
    scrolls: Vec<(EntityId, Pixels)>,
}

impl LibraryPageScrolls {
    /// `collapse` is the heading's, which it reads as it lays out.
    pub fn new(collapse: Rc<RefCell<HeaderCollapse>>) -> Self {
        Self { collapse, scrolls: Vec::new() }
    }

    /// `view` scrolls at `offset`. It takes the lead if `leads`.
    fn put(&mut self, view: EntityId, offset: Pixels, leads: bool, cx: &mut Context<Self>) {
        self.scrolls.retain(|(other, _)| *other != view);
        let place = if leads { 0 } else { self.scrolls.len() };
        self.scrolls.insert(place, (view, offset));
        self.follow(cx);
    }

    fn remove(&mut self, view: EntityId, cx: &mut Context<Self>) {
        self.scrolls.retain(|(other, _)| *other != view);
        self.follow(cx);
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let offset = self.scrolls.first().map_or(Pixels::ZERO, |(_, offset)| *offset);
        if self.collapse.borrow_mut().update(offset).is_some() {
            cx.notify();
        }
    }
}

/// One view's scroll on the Library's page. The view keeps this while it is on the page, and
/// leaves the page when it is released.
pub struct PageScroll {
    scrolls: Entity<LibraryPageScrolls>,
    view: EntityId,
    _departure: Subscription,
}

impl PageScroll {
    /// The view of `cx` appeared on the page with its scroll at `offset`. It leads at once if
    /// `leads`, as a view's list does.
    pub fn appeared<V: 'static>(
        scrolls: &Entity<LibraryPageScrolls>,
        offset: Pixels,
        leads: bool,
        cx: &mut Context<V>,
    ) -> Self {
        let view = cx.entity_id();
        scrolls.update(cx, |scrolls, cx| scrolls.put(view, offset, leads, cx));
        let page = scrolls.clone();
        let departure = cx.on_release(move |_, cx| {
            page.update(cx, |page, cx| page.remove(view, cx));
        });
        Self { scrolls: scrolls.clone(), view, _departure: departure }
    }

    /// The person, or the view, moved the scroll to `offset`: it leads.
    pub fn moved(&self, offset: Pixels, cx: &mut App) {
        self.scrolls.update(cx, |scrolls, cx| scrolls.put(self.view, offset, true, cx));
    }
}
