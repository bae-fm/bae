use bae_bridge::{BridgeHistoryPlay, BridgeListCountExtra};
use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::{App, AppContext, Entity};

use crate::{BridgeListQueries, PaginatedList};

pub type HistoryQueries = BridgeListQueries<BridgeHistoryPlay, BridgeListCountExtra>;
pub type HistoryList = PaginatedList<BridgeHistoryPlay, String, BridgeListCountExtra>;

/// The History pane's current request. The list delivers its displayed filter menu with its rows.
pub struct HistoryStore {
    queries: Box<dyn Fn(Option<String>) -> HistoryQueries>,
    requested: Option<String>,
    active: bool,
}

impl HistoryStore {
    pub fn new(
        queries: impl Fn(Option<String>) -> HistoryQueries + 'static,
        unanswered: UnansweredCount,
        on_cancel_error: impl Fn(BridgeError) + 'static,
        cx: &mut App,
    ) -> (Self, Entity<HistoryList>) {
        let list = cx.new(|_| {
            HistoryList::new(queries(None), unanswered, |play| play.id.clone(), on_cancel_error)
        });
        (Self { queries: Box::new(queries), requested: None, active: false }, list)
    }

    pub fn show(&mut self, member: Option<String>, list: &Entity<HistoryList>, cx: &mut App) {
        let active = std::mem::replace(&mut self.active, true);
        if self.requested != member {
            let queries = (self.queries)(member.clone());
            self.requested = member;
            list.update(cx, |list, cx| list.replace(queries, cx));
        } else if !active {
            list.update(cx, |list, cx| list.retry(cx));
        }
    }

    pub fn deactivate(&mut self, list: &Entity<HistoryList>, cx: &mut App) {
        self.active = false;
        list.update(cx, |list, _| drop(list.suspend()));
    }
}
