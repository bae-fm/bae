use std::io;

use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_services::{AlbumCard, BridgeListQueries, PaginatedList};
use bae_gpui_bae_kit_store::{SubscriptionEnd, UnansweredCount};
use gpui::{App, AppContext, Context, Entity, Task};

use crate::{
    sort_criterion_representable::{SortCriteria, SortCriterionField},
    user_defaults_codable::BrowseSortPreferences,
};

type BrowseList<Row, Extra, Sections> = PaginatedList<Row, String, Extra, Sections, AlbumCard>;
type Queries<Row, Extra, Sections> = BridgeListQueries<Row, Extra, Sections, AlbumCard>;
type Open<F, Row, Extra, Sections> =
    Box<dyn Fn(Vec<<F as SortCriterionField>::Criterion>) -> Queries<Row, Extra, Sections>>;

/// Keeps one view's list, viewport and sort across pane changes.
pub struct BrowseListSlot<F: SortCriterionField, Row: 'static, Extra: 'static, Sections: 'static> {
    preferences: BrowseSortPreferences,
    sort: SortCriteria<F>,
    opened_sort: SortCriteria<F>,
    shown_sort: Option<SortCriteria<F>>,
    write: Option<Task<()>>,
    open: Open<F, Row, Extra, Sections>,
    list: Entity<BrowseList<Row, Extra, Sections>>,
    active: bool,
    order_changed: bool,
}

impl<F: SortCriterionField, Row: 'static, Extra: 'static, Sections: 'static>
    BrowseListSlot<F, Row, Extra, Sections>
{
    pub fn new(
        preferences: BrowseSortPreferences,
        sort: SortCriteria<F>,
        open: impl Fn(Vec<F::Criterion>) -> Queries<Row, Extra, Sections> + 'static,
        identify: impl Fn(&Row) -> String + 'static,
        count: UnansweredCount,
        on_cancel_error: impl Fn(BridgeError) + 'static,
        cx: &mut App,
    ) -> (Entity<Self>, Entity<BrowseList<Row, Extra, Sections>>) {
        let list =
            cx.new(|_| PaginatedList::new(open(sort.bridge()), count, identify, on_cancel_error));
        let slot = cx.new(|cx| {
            cx.observe(&list, |slot: &mut Self, list, cx| {
                if list.read(cx).has_requested_window()
                    && slot.shown_sort.as_ref() != Some(&slot.opened_sort)
                {
                    slot.shown_sort = Some(slot.opened_sort.clone());
                    cx.notify();
                }
            })
            .detach();
            Self {
                preferences,
                opened_sort: sort.clone(),
                shown_sort: None,
                sort,
                write: None,
                open: Box::new(open),
                list: list.clone(),
                active: false,
                order_changed: false,
            }
        });
        (slot, list)
    }

    pub fn sort(&self) -> &SortCriteria<F> {
        &self.sort
    }

    pub fn shown_sort(&self) -> Option<&SortCriteria<F>> {
        self.shown_sort.as_ref()
    }

    pub fn set_sort(
        &mut self,
        sort: SortCriteria<F>,
        on_error: impl FnOnce(io::Error, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) where
        F: Send,
    {
        let preceding = self.write.take();
        if preceding.is_none() && self.sort == sort {
            return;
        }
        let preferences = self.preferences.clone();
        self.write = Some(cx.spawn(async move |slot, cx| {
            if let Some(preceding) = preceding {
                preceding.await;
            }
            let save = {
                let sort = sort.clone();
                cx.background_spawn(async move { preferences.write(&sort) })
            };
            let result = save.await;
            drop(slot.update(cx, |slot, cx| match result {
                Ok(()) if slot.sort != sort => {
                    slot.sort = sort;
                    slot.reload(cx);
                    cx.notify();
                }
                Ok(()) => {}
                Err(error) => on_error(error, cx),
            }));
        }));
    }

    /// A grouping change uses the same replacement path as a sort change.
    pub fn reload(&mut self, cx: &mut Context<Self>) {
        self.order_changed = true;
        if self.active {
            self.show(cx);
        }
    }

    pub fn show(&mut self, cx: &mut Context<Self>) {
        self.active = true;
        if std::mem::take(&mut self.order_changed) {
            let queries = (self.open)(self.sort.bridge());
            self.opened_sort = self.sort.clone();
            self.list.update(cx, |list, cx| list.replace(queries, cx));
        } else {
            self.list.update(cx, PaginatedList::resume);
        }
    }

    pub fn suspend(&mut self, cx: &mut Context<Self>) -> [SubscriptionEnd; 3] {
        self.active = false;
        self.list.update(cx, |list, _| list.suspend())
    }
}
