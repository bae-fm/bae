use bae_bridge::{
    BridgeHistoryMember, BridgeHistoryPlay, BridgeHistoryShown, BridgeListCountExtra,
};
use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::{App, AppContext, Entity};

use crate::{BridgeListQueries, PaginatedList};

pub type HistoryQueries = BridgeListQueries<BridgeHistoryPlay, HistoryCountExtra>;
pub type HistoryList = PaginatedList<BridgeHistoryPlay, String, HistoryCountExtra>;

/// What a History count answers beside its number: the person it was read for,
/// and its menu of whose plays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryCountExtra {
    /// The person whose plays the count was read for, none for everyone's.
    pub member: Option<String>,
    pub members: Vec<BridgeHistoryMember>,
    pub shown: BridgeHistoryShown,
}

impl HistoryCountExtra {
    /// The extra of a count of `member`'s plays that core answered with `extra`,
    /// none when `extra` is another list's.
    pub fn read_for(member: Option<&str>, extra: BridgeListCountExtra) -> Option<Self> {
        match extra {
            BridgeListCountExtra::History { members, shown } => {
                Some(Self { member: member.map(str::to_owned), members, shown })
            }
            BridgeListCountExtra::None => None,
        }
    }
}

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

    /// Read `member`'s plays, or everyone's. A page that shows the plays again
    /// starts at the newest one, so the list forgets where the last page was.
    pub fn show(&mut self, member: Option<String>, list: &Entity<HistoryList>, cx: &mut App) {
        let active = std::mem::replace(&mut self.active, true);
        if !active || self.requested != member {
            let queries = (self.queries)(member.clone());
            self.requested = member;
            list.update(cx, |list, cx| list.replace(queries, cx));
        }
    }

    pub fn deactivate(&mut self, list: &Entity<HistoryList>, cx: &mut App) {
        self.active = false;
        list.update(cx, |list, _| drop(list.suspend()));
    }
}
