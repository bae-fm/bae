use std::{rc::Rc, sync::Arc};

use bae_bridge_playback::{
    BridgeListedCastReceiver, BridgeMediaControlPlayback, BridgePlayback, BridgePlaybackTimeline,
    BridgePlaybackValues, BridgePreviewState, BridgeQueueEntry, BridgeQueueStatus,
};
use bae_gpui_bae_kit::{
    playback_line::{PlaybackLine, PlaybackSubject},
    BridgeError,
};
use bae_gpui_bae_kit_store::{Delivery, PulledValues, ScreenSubscription, UnansweredCount};
use gpui::{App, AppContext, Context, Entity, Subscription};

use crate::bridge_list_queries::values;

type Mirror<V> = Entity<Option<Result<V, BridgeError>>>;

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

pub struct PlaybackMirrors {
    pub values: Mirror<BridgePlaybackValues>,
    pub queue_status: Mirror<BridgeQueueStatus>,
    pub up_next: Mirror<Vec<BridgeQueueEntry>>,
    pub preview: Mirror<BridgePreviewState>,
    pub media_control: Mirror<BridgeMediaControlPlayback>,
    pub timeline: Mirror<BridgePlaybackTimeline>,
    pub receivers: Mirror<Vec<BridgeListedCastReceiver>>,
    pub picker_empty: Mirror<bool>,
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

    /// Start one pull loop per concern, with the stop handles kept by the session.
    pub fn follow(
        self,
        unanswered: &UnansweredCount,
        on_read_error: impl Fn(&'static str, &BridgeError) + 'static,
        cx: &mut App,
    ) -> (PlaybackMirrors, [ScreenSubscription; 8]) {
        let on_error: Rc<ReadError> = Rc::new(on_read_error);
        let (values, values_read) =
            follow(self.values, unanswered, "Read playback", on_error.clone(), cx);
        let (queue_status, queue_read) =
            follow(self.queue_status, unanswered, "Read queue status", on_error.clone(), cx);
        let (up_next, up_next_read) =
            follow(self.up_next, unanswered, "Read Up Next", on_error.clone(), cx);
        let (preview, preview_read) =
            follow(self.preview, unanswered, "Read file preview", on_error.clone(), cx);
        let (media_control, media_read) =
            follow(self.media_control, unanswered, "Read media controls", on_error.clone(), cx);
        let (timeline, timeline_read) =
            follow(self.timeline, unanswered, "Read playback timing", on_error.clone(), cx);
        let (receivers, receivers_read) =
            follow(self.receivers, unanswered, "Read cast receivers", on_error.clone(), cx);
        let (picker_empty, picker_read) =
            follow(self.picker_empty, unanswered, "Read cast availability", on_error, cx);
        (
            PlaybackMirrors {
                values,
                queue_status,
                up_next,
                preview,
                media_control,
                timeline,
                receivers,
                picker_empty,
            },
            [
                values_read,
                queue_read,
                up_next_read,
                preview_read,
                media_read,
                timeline_read,
                receivers_read,
                picker_read,
            ],
        )
    }
}

type ReadError = dyn Fn(&'static str, &BridgeError);

fn follow<V: PartialEq + 'static>(
    source: Arc<PulledValues<V>>,
    unanswered: &UnansweredCount,
    operation: &'static str,
    on_error: Rc<ReadError>,
    cx: &mut App,
) -> (Mirror<V>, ScreenSubscription) {
    let mut read = ScreenSubscription::default();
    let mirror = cx.new(|cx: &mut Context<Option<Result<V, BridgeError>>>| {
        let on_cancel_error = on_error.clone();
        read.start_filtered(
            source,
            unanswered,
            cx,
            move |shown, answer| {
                if let Err(error) = &answer {
                    on_error(operation, error);
                }
                if shown.as_ref() == Some(&answer) {
                    return Delivery::Unchanged;
                }
                *shown = Some(answer);
                Delivery::Changed
            },
            move |error| on_cancel_error(operation, &error),
        );
        None
    });
    (mirror, read)
}

impl PlaybackMirrors {
    pub fn follow_line<T: 'static>(
        &self,
        subject: PlaybackSubject,
        mut receive: impl FnMut(&mut T, Option<&PlaybackLine>, &mut Context<T>) + 'static,
        cx: &mut Context<T>,
    ) -> (Option<PlaybackLine>, Subscription) {
        let initial = mirrored_line(self.timeline.read(cx), &subject);
        let mut last = initial.clone();
        let subscription = cx.observe(&self.timeline, move |leaf, timeline, cx| {
            let next = mirrored_line(timeline.read(cx), &subject);
            if last != next {
                last = next;
                receive(leaf, last.as_ref(), cx);
            }
        });
        (initial, subscription)
    }
}

fn mirrored_line(
    timeline: &Option<Result<BridgePlaybackTimeline, BridgeError>>,
    subject: &PlaybackSubject,
) -> Option<PlaybackLine> {
    line_for(timeline.as_ref()?.as_ref().ok()?, subject)
}

pub(crate) fn line_for(
    timeline: &BridgePlaybackTimeline,
    subject: &PlaybackSubject,
) -> Option<PlaybackLine> {
    match subject {
        PlaybackSubject::Track(id) => timeline
            .library
            .as_ref()
            .filter(|point| &point.track_id == id)
            .cloned()
            .map(PlaybackLine::from),
        PlaybackSubject::Preview(target) => timeline
            .preview
            .as_ref()
            .filter(|point| &point.target == target)
            .cloned()
            .map(PlaybackLine::from),
    }
}
