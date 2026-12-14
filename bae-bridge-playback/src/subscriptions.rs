//! The calls that open the playback screens' live reads and feeds.

use std::sync::Arc;

use bae_bridge_shared::fast_value_stream::deliver_until;
use bae_bridge_shared::lists::view::Visible;
use bae_store::live_query::LiveValues;

use crate::reads;
use crate::screens;
use crate::upcoming_list;
use crate::BridgePlayback;

impl BridgePlayback {
    /// The values of `query` until the library closes.
    fn live<Value: Clone + PartialEq + Send + Sync + 'static>(
        &self,
        query: coven::LiveQuery<Value, bae_store::DbError>,
    ) -> LiveValues<Value> {
        self.library.manager().values_until_closed(query)
    }
}

#[uniffi::export]
impl BridgePlayback {
    /// The queue's status as its screens show it, now and after each change.
    pub fn subscribe_queue_status(&self) -> Arc<screens::QueueStatusSubscription> {
        let query = reads::queue::subscribe_queue_status(self.library.store());
        screens::queue_status(self.live(query), self.runtime.clone())
    }

    /// Up Next as its screens show it, now and after each change.
    pub fn subscribe_up_next(&self) -> Arc<screens::UpNextSubscription> {
        let query = reads::queue::subscribe_up_next(self.library.store());
        screens::up_next(self.live(query), self.runtime.clone())
    }

    /// The tracks the system media session lists after the playing one: the
    /// Up Next tracks, then the context lane's tracks in their current order,
    /// at most `limit` in all, now and after each change.
    pub fn subscribe_session_up_next(&self, limit: u32) -> Arc<screens::SessionUpNextSubscription> {
        let query = reads::queue::subscribe_session_up_next(self.library.store(), limit);
        screens::session_up_next(self.live(query), self.runtime.clone())
    }

    /// Read the context's tracks after the playing one through their view,
    /// which keeps one live window of the list around the rows from position
    /// `first` to position `last` on screen, and moves it as the screen
    /// reports other rows. The tracks come in the context lane's order, or in
    /// its shuffled order when `shuffled` is true.
    pub fn subscribe_upcoming_view(
        &self,
        shuffled: bool,
        first: u64,
        last: u64,
    ) -> Arc<screens::UpcomingViewSubscription> {
        let view = bae_bridge_shared::lists::reads::open_list_view(
            self.library.manager(),
            upcoming_list::upcoming_list(&self.library, shuffled),
            Visible::new(first, last),
        );
        screens::list_view(view, self.runtime.clone())
    }

    /// Read live how many tracks come after the playing one.
    pub fn subscribe_upcoming_count(
        &self,
        shuffled: bool,
    ) -> Arc<screens::UpcomingCountSubscription> {
        screens::upcoming_count(
            upcoming_list::upcoming_count(&self.library, shuffled),
            self.runtime.clone(),
        )
    }

    /// What playback is doing, apart from where it is in what it plays: the
    /// first value at once, then one after each change.
    pub fn subscribe_playback_values(&self) -> Arc<screens::PlaybackValuesSubscription> {
        let query = reads::subscribe_playback_values(self.library.store());
        screens::playback_values(self.live(query), self.runtime.clone())
    }

    /// What the system's media controls show, now and after each change.
    pub fn subscribe_media_control(&self) -> Arc<screens::MediaControlSubscription> {
        let query = reads::subscribe_media_control(self.library.store());
        screens::media_control(self.live(query), self.runtime.clone())
    }

    /// What the preview player holds, now and after each change.
    pub fn subscribe_preview(&self) -> Arc<screens::PreviewSubscription> {
        let query = reads::subscribe_preview(self.library.store());
        screens::preview(self.live(query), self.runtime.clone())
    }

    /// Where playback is, as lines to move along: the timeline now, then
    /// each time playback leaves a line.
    pub fn subscribe_playback_timeline(&self) -> Arc<screens::PlaybackTimelineSubscription> {
        let query = reads::timeline::subscribe(self.library.store());
        screens::playback_timeline(self.live(query), self.runtime.clone())
    }

    /// Write the parts of the playing track whose bytes this device holds
    /// into a stream keyed by track id, the playing track's alone.
    pub fn feed_track_buffered(&self) -> Arc<screens::TrackBufferedStream> {
        screens::track_buffered(self.runtime.clone(), |stop, writes| {
            let library = self.library.clone();
            let feeding = async move { writes(&library).await };
            deliver_until(&self.library, self.diagnostics.clone(), stop, feeding);
        })
    }
}

#[cfg(test)]
#[path = "subscriptions_tests.rs"]
mod tests;
