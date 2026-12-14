//! `AppHandle`'s calls that open a screen's live read of the library: each
//! hands back a pull object built in [`crate::screens`], over the services'
//! subscription.

use std::sync::Arc;

use super::*;

#[uniffi::export]
impl AppHandle {
    /// Read `list` through its view, which keeps one live window of the list
    /// around the rows from position `first` to position `last` on screen,
    /// and moves it as the screen reports other rows. Fails for a list whose
    /// request names a person by an id that is no member id.
    pub fn subscribe_list_view(
        &self,
        list: BridgeList,
        first: u64,
        last: u64,
    ) -> Result<Arc<crate::ListViewSubscription>, BridgeError> {
        let services = &self.services;
        let reads = match list {
            BridgeList::History { member } => {
                services.history_list(bae_bridge_shared::from_app::history_filter(member)?)
            }
        };
        Ok(crate::screens::list_view(
            services
                .open_list_view(reads, bae_bridge_shared::lists::view::Visible::new(first, last)),
            self.runtime.clone(),
        ))
    }

    /// Read live the `limit` rows of `list` from position `offset`: core reads
    /// the key of the row at `offset` once, then follows at most `limit` rows
    /// from that key, none for a page past the list's end, again after each
    /// write that changes them.
    pub fn subscribe_list_page(
        &self,
        list: BridgePagedList,
        offset: u64,
        limit: u64,
    ) -> Arc<crate::ListPageSubscription> {
        let services = &self.services;
        let page = bae_store::ListPage { offset, limit };
        let live = match list {
            BridgePagedList::SearchAlbums { query } => {
                services.subscribe_search_album_page(BridgeList::search_query(&query), page)
            }
        };
        crate::screens::list_page(live, self.runtime.clone())
    }

    /// Read live how many rows the paged list `list` has, with the values its
    /// count carries (`BridgeListCountExtra`).
    pub fn subscribe_list_page_count(
        &self,
        list: BridgePagedList,
    ) -> Arc<crate::ListCountSubscription> {
        let services = &self.services;
        let live = match list {
            BridgePagedList::SearchAlbums { query } => {
                services.subscribe_search_album_count(BridgeList::search_query(&query))
            }
        };
        crate::screens::list_count(live, self.runtime.clone())
    }

    /// Read live how many rows `list` has, with the values its count carries
    /// (`BridgeListCountExtra`). Fails for a list whose request names a
    /// person by an id that is no member id.
    pub fn subscribe_list_count(
        &self,
        list: BridgeList,
    ) -> Result<Arc<crate::ListCountSubscription>, BridgeError> {
        let live = match list {
            BridgeList::History { member } => self
                .services
                .subscribe_history_count(bae_bridge_shared::from_app::history_filter(member)?),
        };
        Ok(crate::screens::list_count(live, self.runtime.clone()))
    }
}

#[cfg(test)]
#[path = "artist_search_tests.rs"]
mod artist_search_tests;
