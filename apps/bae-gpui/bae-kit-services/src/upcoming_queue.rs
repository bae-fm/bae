use std::rc::Rc;

use bae_bridge_playback::{BridgeQueueEntry, BridgeQueueStatus};
use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::{App, AppContext, Entity};

use crate::{BridgeListQueries, PaginatedList};

pub type UpcomingQueries = BridgeListQueries<BridgeQueueEntry>;
pub type UpcomingList = PaginatedList<BridgeQueueEntry, String>;

pub struct UpcomingQueue {
    queries: Box<dyn Fn(bool) -> UpcomingQueries>,
    order: Option<bool>,
    showing: bool,
    on_cancel_error: Rc<dyn Fn(BridgeError)>,
}

impl UpcomingQueue {
    pub fn new(
        queries: impl Fn(bool) -> UpcomingQueries + 'static,
        on_cancel_error: impl Fn(BridgeError) + 'static,
    ) -> Self {
        Self {
            queries: Box::new(queries),
            order: None,
            showing: false,
            on_cancel_error: Rc::new(on_cancel_error),
        }
    }

    pub fn apply_status(
        &mut self,
        status: &BridgeQueueStatus,
        list: &mut Option<Entity<UpcomingList>>,
        unanswered: &UnansweredCount,
        cx: &mut App,
    ) {
        let next = status.context.as_ref().map(|_| status.shuffled);
        if std::mem::replace(&mut self.order, next) != next && self.showing {
            self.show_order(list, unanswered, cx);
        }
    }

    pub fn activate(
        &mut self,
        list: &mut Option<Entity<UpcomingList>>,
        unanswered: &UnansweredCount,
        cx: &mut App,
    ) {
        if !std::mem::replace(&mut self.showing, true) {
            self.show_order(list, unanswered, cx);
        }
    }

    pub fn deactivate(&mut self, list: &mut Option<Entity<UpcomingList>>, cx: &mut App) {
        self.showing = false;
        Self::close(list, cx);
    }

    fn show_order(
        &self,
        target: &mut Option<Entity<UpcomingList>>,
        unanswered: &UnansweredCount,
        cx: &mut App,
    ) {
        let Some(order) = self.order else {
            Self::close(target, cx);
            return;
        };
        let queries = (self.queries)(order);
        if let Some(list) = target {
            list.update(cx, |list, cx| list.replace(queries, cx));
            return;
        }
        let on_cancel_error = self.on_cancel_error.clone();
        let list = cx.new(|cx| {
            let mut list = UpcomingList::new(
                queries,
                unanswered.clone(),
                |row| row.entry_id.clone(),
                move |error| on_cancel_error(error),
            );
            list.open(cx);
            list
        });
        *target = Some(list);
    }

    fn close(target: &mut Option<Entity<UpcomingList>>, cx: &mut App) {
        if let Some(list) = target.take() {
            list.update(cx, |list, _| drop(list.suspend()));
        }
    }
}
