//! The playback queue's live reads on [`AppServices`]: the queue status, Up
//! Next and the list of tracks after the playing one, each read from the queue
//! tables.

use super::*;

impl AppServices {
    /// The queue's status as its screens show it: the first value at once,
    /// then one after each write that changes it.
    pub fn subscribe_queue_status(
        &self,
    ) -> bae_store::live_query::LiveValues<bae_playback::QueueStatus> {
        let manager = self.library.manager();
        manager
            .values_until_closed(bae_playback::tables::subscribe_queue_status(self.library.store()))
    }

    /// Up Next as its screens show it: the first value at once, then one
    /// after each write that changes it.
    pub fn subscribe_up_next(
        &self,
    ) -> bae_store::live_query::LiveValues<Vec<bae_playback::QueueItem>> {
        let manager = self.library.manager();
        manager.values_until_closed(bae_playback::tables::subscribe_up_next(self.library.store()))
    }

    /// Returns the tracks a system media session lists after the playing one:
    /// the Up Next tracks, then the context lane's tracks in queue order, at
    /// most `limit` in all. The stream yields the first value at once, then a
    /// new value after each write that changes these tracks.
    pub fn subscribe_session_up_next(
        &self,
        limit: u64,
    ) -> bae_store::live_query::LiveValues<Vec<bae_playback::QueueItem>> {
        let manager = self.library.manager();
        manager.values_until_closed(bae_playback::tables::subscribe_session_up_next(
            self.library.store(),
            limit,
        ))
    }

    /// The reads of the tracks after the playing one, in the context lane's
    /// order, or in its shuffled order when `shuffled` is true.
    pub fn upcoming_list(&self, shuffled: bool) -> crate::lists::ListReads {
        super::list_reads::list_reads(
            self,
            move |services, window| services.subscribe_upcoming_window(shuffled, window),
            move |services, key| services.subscribe_upcoming_position(shuffled, key),
            move |services, position| async move {
                bae_playback::tables::upcoming_key_at(services.library.store(), shuffled, position)
                    .await
            },
        )
    }

    /// One window of the tracks after the playing one, a range of the context
    /// lane's position order, or of its shuffled order when `shuffled` is
    /// true. Coven reruns it when a write adds, removes or moves a track in
    /// the range, and when the playing track changes.
    pub fn subscribe_upcoming_window(
        &self,
        shuffled: bool,
        window: bae_store::ListWindow,
    ) -> crate::lists::LiveListWindow {
        super::list_reads::list_window(
            self.library.manager(),
            bae_playback::tables::subscribe_upcoming_window(self.library.store(), shuffled, window),
            |read| crate::lists::ListWindowValue::of(read, crate::lists::ListRows::Upcoming),
        )
    }

    /// How many tracks come after the playing one.
    pub fn subscribe_upcoming_count(
        &self,
        shuffled: bool,
    ) -> bae_store::live_query::LiveValues<crate::lists::ListCount> {
        super::list_reads::list_rows(
            self.library.manager(),
            bae_playback::tables::subscribe_upcoming_count(self.library.store(), shuffled),
        )
    }

    /// How many upcoming tracks come before the row at `key`.
    pub fn subscribe_upcoming_position(
        &self,
        shuffled: bool,
        key: bae_store::list_windows::OrderKey,
    ) -> bae_bridge_shared::lists::values::LiveListPosition {
        super::list_reads::list_position(
            self.library.manager(),
            bae_playback::tables::subscribe_upcoming_position(self.library.store(), shuffled, key),
        )
    }
}
