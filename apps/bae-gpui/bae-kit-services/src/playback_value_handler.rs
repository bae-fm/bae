use bae_bridge_playback::{BridgePlaybackValues, BridgeQueueEntry, BridgeQueueStatus};
use gpui::{App, Entity};

use crate::{CastStore, PlaybackStore};

pub(crate) struct PlaybackValueHandler {
    playback_store: Entity<PlaybackStore>,
    cast_store: CastStore,
}

impl PlaybackValueHandler {
    pub(crate) fn new(playback_store: Entity<PlaybackStore>, cast_store: CastStore) -> Self {
        Self { playback_store, cast_store }
    }

    pub(crate) fn apply(&self, values: BridgePlaybackValues, cx: &mut App) {
        self.cast_store.apply_status(values.remote, cx);
        self.playback_store.update(cx, |store, cx| {
            store.apply_level(values.volume, values.is_muted, cx);
            store.set_failure(values.failure, cx);
            store.apply(values.state, cx);
        });
    }

    pub(crate) fn apply_queue_status(&self, status: BridgeQueueStatus, cx: &mut App) {
        self.playback_store.update(cx, |store, cx| store.apply_queue_status(status, cx));
    }

    pub(crate) fn apply_up_next(&self, entries: Vec<BridgeQueueEntry>, cx: &mut App) {
        self.playback_store.update(cx, |store, cx| store.apply_up_next(entries, cx));
    }
}
