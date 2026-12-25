use std::io;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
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
    /// The sort that the person asked for last, which `sort` becomes once its save returns.
    asked_sort: SortCriteria<F>,
    /// How many saves of the sort have started.
    saves: usize,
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
                asked_sort: sort.clone(),
                saves: 0,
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

    /// Apply `change` to the sort that the person asked for last, which may still be saving, and
    /// save the result.
    pub fn edit_sort(
        &mut self,
        change: impl FnOnce(&mut SortCriteria<F>) -> Result<(), BridgeError>,
        on_error: impl FnOnce(io::Error, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> Result<(), BridgeError>
    where
        F: Send,
    {
        let mut sort = self.asked_sort.clone();
        change(&mut sort)?;
        if sort == self.asked_sort {
            return Ok(());
        }
        self.asked_sort = sort.clone();
        self.saves += 1;
        let save_number = self.saves;
        let preceding = self.write.take();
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
            slot.update_unless_released(cx, |slot, cx| {
                match result {
                    Ok(()) if slot.sort != sort => {
                        slot.sort = sort;
                        slot.reload(cx);
                        cx.notify();
                    }
                    Ok(()) => {}
                    Err(error) => on_error(error, cx),
                }
                // With no later save to come, the next edit starts from the saved sort.
                if slot.saves == save_number {
                    slot.asked_sort.clone_from(&slot.sort);
                }
            });
        }));
        Ok(())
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
