use std::{rc::Rc, sync::Arc};

use bae_bridge_playback::{
    BridgeListedCastReceiver, BridgeMediaControlPlayback, BridgePlayback, BridgePlaybackTimeline,
    BridgePlaybackValues, BridgePreviewState, BridgeQueueEntry, BridgeQueueStatus,
    BridgeTrackBuffered,
};
use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_store::{
    Delivery, LatestFeed, PulledValues, ScreenSubscription, SubscriptionEnd, UnansweredCount,
};
use gpui::{App, Context, Entity};

use crate::{
    bridge_list_queries::values, playback_value_handler::PlaybackValueHandler, CastStore,
    PlaybackStore,
};

/// The playback reads the open library's handle gives.
pub struct PlaybackSources {
    pub values: Arc<PulledValues<BridgePlaybackValues>>,
    pub queue_status: Arc<PulledValues<BridgeQueueStatus>>,
    pub up_next: Arc<PulledValues<Vec<BridgeQueueEntry>>>,
    pub preview: Arc<PulledValues<BridgePreviewState>>,
    pub media_control: Arc<PulledValues<BridgeMediaControlPlayback>>,
    pub timeline: Arc<PulledValues<BridgePlaybackTimeline>>,
    pub receivers: Arc<PulledValues<Vec<BridgeListedCastReceiver>>>,
    pub picker_empty: Arc<PulledValues<bool>>,
}

impl PlaybackSources {
    pub(crate) fn live(playback: Arc<BridgePlayback>) -> Self {
        Self {
            values: values!(playback.subscribe_playback_values(), std::convert::identity),
            queue_status: values!(playback.subscribe_queue_status(), std::convert::identity),
            up_next: values!(playback.subscribe_up_next(), std::convert::identity),
            preview: values!(playback.subscribe_preview(), std::convert::identity),
            media_control: values!(playback.subscribe_media_control(), std::convert::identity),
            timeline: values!(playback.subscribe_playback_timeline(), std::convert::identity),
            receivers: values!(playback.subscribe_cast_receivers(), std::convert::identity),
            picker_empty: values!(
                playback.subscribe_cast_picker_lists_nothing(),
                std::convert::identity
            ),
        }
    }
}

type ReadError = dyn Fn(&'static str, &BridgeError, &mut App);
type CancelError = dyn Fn(&'static str, &BridgeError);

/// The reads that last as long as the open library, which write into its stores.
pub struct CommonSubscriptions {
    playback_values: PlaybackValueHandler,
    playback_store: Entity<PlaybackStore>,
    cast_store: CastStore,
    reads: [ScreenSubscription; 8],
    track_buffered: Option<LatestFeed<BridgeTrackBuffered>>,
}

impl CommonSubscriptions {
    /// Start each read. `on_read_error` hears each failed answer and `on_cancel_error` each failed
    /// cancellation, both with what was being read.
    pub fn start(
        sources: PlaybackSources,
        track_buffered: LatestFeed<BridgeTrackBuffered>,
        playback_store: Entity<PlaybackStore>,
        cast_store: CastStore,
        unanswered: &UnansweredCount,
        on_read_error: impl Fn(&'static str, &BridgeError, &mut App) + 'static,
        on_cancel_error: impl Fn(&'static str, &BridgeError) + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        let on_read_error: Rc<ReadError> = Rc::new(on_read_error);
        let on_cancel_error: Rc<CancelError> = Rc::new(on_cancel_error);
        let failures = (on_read_error, on_cancel_error);
        let reads = [
            read(sources.values, unanswered, "Read playback", &failures, cx, |this, answer, cx| {
                match answer {
                    Ok(values) => this.playback_values.apply(values, cx),
                    Err(error) => this
                        .playback_store
                        .update(cx, |store, cx| store.fail_values_read(error, cx)),
                }
            }),
            read(
                sources.timeline,
                unanswered,
                "Read playback timing",
                &failures,
                cx,
                |this, answer, cx| {
                    if let Ok(timeline) = answer {
                        this.playback_store
                            .update(cx, |store, cx| store.apply_timeline(timeline, cx));
                    }
                },
            ),
            read(
                sources.receivers,
                unanswered,
                "Read cast receivers",
                &failures,
                cx,
                |this, answer, cx| {
                    if let Ok(receivers) = answer {
                        this.cast_store.set_receivers(receivers, cx);
                    }
                },
            ),
            read(
                sources.picker_empty,
                unanswered,
                "Read cast availability",
                &failures,
                cx,
                |this, answer, cx| {
                    if let Ok(lists_nothing) = answer {
                        this.cast_store.set_lists_nothing(lists_nothing, cx);
                    }
                },
            ),
            read(
                sources.queue_status,
                unanswered,
                "Read queue status",
                &failures,
                cx,
                |this, answer, cx| match answer {
                    Ok(status) => this.playback_values.apply_queue_status(status, cx),
                    Err(error) => this
                        .playback_store
                        .update(cx, |store, cx| store.fail_queue_status_read(error, cx)),
                },
            ),
            read(
                sources.media_control,
                unanswered,
                "Read media controls",
                &failures,
                cx,
                |this, answer, cx| {
                    if let Ok(media) = answer {
                        this.playback_store
                            .update(cx, |store, cx| store.apply_media_control(media, cx));
                    }
                },
            ),
            read(sources.up_next, unanswered, "Read Up Next", &failures, cx, |this, answer, cx| {
                if let Ok(entries) = answer {
                    this.playback_values.apply_up_next(entries, cx);
                }
            }),
            read(
                sources.preview,
                unanswered,
                "Read file preview",
                &failures,
                cx,
                |this, answer, cx| {
                    if let Ok(preview) = answer {
                        this.playback_store
                            .update(cx, |store, cx| store.apply_preview(preview, cx));
                    }
                },
            ),
        ];
        Self {
            playback_values: PlaybackValueHandler::new(playback_store.clone(), cast_store.clone()),
            playback_store,
            cast_store,
            reads,
            track_buffered: Some(track_buffered),
        }
    }

    /// Stop each read. The ends are of the reads, which closing the library waits for.
    pub fn stop(&mut self) -> [SubscriptionEnd; 8] {
        drop(self.track_buffered.take());
        self.reads.each_mut().map(ScreenSubscription::stop)
    }
}

fn read<V: PartialEq + 'static>(
    source: Arc<PulledValues<V>>,
    unanswered: &UnansweredCount,
    operation: &'static str,
    (on_read_error, on_cancel_error): &(Rc<ReadError>, Rc<CancelError>),
    cx: &Context<CommonSubscriptions>,
    mut apply: impl FnMut(&mut CommonSubscriptions, Result<V, BridgeError>, &mut Context<CommonSubscriptions>)
        + 'static,
) -> ScreenSubscription {
    let on_read_error = on_read_error.clone();
    let on_cancel_error = on_cancel_error.clone();
    let mut read = ScreenSubscription::default();
    read.start_with_context(
        source,
        unanswered,
        cx,
        move |subscriptions, answer, cx| {
            if let Err(error) = &answer {
                on_read_error(operation, error, cx);
            }
            apply(subscriptions, answer, cx);
            // The stores tell their observers; this entity shows nothing.
            Delivery::Unchanged
        },
        |_| {},
        move |error| on_cancel_error(operation, &error),
    );
    read
}
