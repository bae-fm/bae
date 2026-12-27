use std::{num::NonZeroU32, ops::Range, rc::Rc, sync::Arc};

use bae_bridge_playback::{
    BridgeLoadingTrack, BridgeMediaControlPlayback, BridgeNowPlayingDisplay, BridgeNowPlayingTrack,
    BridgePlaybackContext, BridgePlaybackErrorReason, BridgePlaybackPauseReason,
    BridgePlaybackTimeline, BridgePlaybackValueState, BridgePreviewState, BridgeQueueEntry,
    BridgeQueueStatus, BridgeRepeatMode, BridgeSidePausePrompt, BridgeTrackBuffered,
    BridgeUpcomingEntry,
};
use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    playback_line::{PlaybackLine, PlaybackSubject},
    BridgeError,
};
use bae_gpui_bae_kit_store::{LatestSource, LatestStream, SubscriptionEnd, UnansweredCount};
use gpui::{App, AppContext, Context, Entity, EntityId, EventEmitter, Pixels, Subscription, Task};

use crate::{
    BridgeListQueries, DrawnListPlace, ListAnchor, PaginatedList, PlaybackSettings, Queue,
};

pub type UpcomingQueries = BridgeListQueries<BridgeUpcomingEntry>;
pub type UpcomingList = PaginatedList<BridgeUpcomingEntry>;

pub struct CurrentTrack<'a> {
    pub id: &'a str,
    pub display: &'a BridgeNowPlayingDisplay,
}

pub trait NowPlaying {
    fn current_track(&self) -> Option<CurrentTrack<'_>>;
    fn is_playing(&self) -> bool;
    fn waits_for_audio(&self) -> bool;
}

impl NowPlaying for BridgePlaybackValueState {
    fn current_track(&self) -> Option<CurrentTrack<'_>> {
        let BridgeNowPlayingTrack { track, display } = match self {
            Self::Stopped => return None,
            Self::Loading {
                track: BridgeLoadingTrack::Unprepared { track_id, display }, ..
            } => {
                return Some(CurrentTrack { id: track_id, display });
            }
            Self::Loading { track: BridgeLoadingTrack::Prepared { track }, .. }
            | Self::Playing { track }
            | Self::Paused { track, .. } => track,
        };
        Some(CurrentTrack { id: &track.track_id, display })
    }

    fn is_playing(&self) -> bool {
        matches!(self, Self::Loading { .. } | Self::Playing { .. })
    }

    fn waits_for_audio(&self) -> bool {
        matches!(self, Self::Loading { waits_on_storage: true, .. })
    }
}

/// The output level after the first playback value. A view that needs readiness observes the store,
/// and observes this entity for the changes of the level.
#[derive(PartialEq)]
pub struct PlaybackLevel {
    volume: f32,
    is_muted: bool,
}

impl PlaybackLevel {
    pub fn volume(&self) -> f32 {
        self.volume
    }

    pub fn is_muted(&self) -> bool {
        self.is_muted
    }
}

/// Queue status can arrive before the first playback value.
#[derive(PartialEq)]
pub struct PlaybackRepeat {
    mode: BridgeRepeatMode,
}

impl PlaybackRepeat {
    pub fn mode(&self) -> &BridgeRepeatMode {
        &self.mode
    }
}

/// Both subscriptions have answered. Each control observes its own value.
#[derive(Clone)]
pub struct PlaybackControls {
    pub level: Entity<PlaybackLevel>,
    pub repeating: Entity<PlaybackRepeat>,
}

/// Tracks went into Up Next: the queue button's badge shows how many.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QueueItemsAdded(pub NonZeroU32);

/// Mirror of core's playback state, which [`CommonSubscriptions`](crate::CommonSubscriptions)
/// writes. Each value that changes separately is an entity of its own, which a view observes. The
/// store itself notifies when the controls appear and when the upcoming list opens, changes or
/// closes.
pub struct PlaybackStore {
    now_playing: Entity<BridgePlaybackValueState>,
    values_read_failure: Entity<Option<BridgeError>>,
    queue_status_read_failure: Entity<Option<BridgeError>>,
    failure: Entity<Option<BridgePlaybackErrorReason>>,
    /// The id of the side-pause prompt the person dismissed, which stays hidden while core's values
    /// keep naming it.
    dismissed_side_pause_prompt_id: Option<String>,
    level: Option<Entity<PlaybackLevel>>,
    repeating: Option<Entity<PlaybackRepeat>>,
    queue_status: Entity<Option<BridgeQueueStatus>>,
    manual_queue: Entity<Vec<BridgeQueueEntry>>,
    preview: Entity<BridgePreviewState>,
    media_control: Entity<Option<BridgeMediaControlPlayback>>,
    track_line: Entity<Option<PlaybackLine>>,
    preview_line: Entity<Option<PlaybackLine>>,
    track_buffered: LatestStream<BridgeTrackBuffered>,
    upcoming: Option<OpenUpcoming>,
    opening_upcoming: Option<(OpenUpcoming, Task<()>)>,
    unanswered: UnansweredCount,
    on_cancel_error: Rc<dyn Fn(BridgeError)>,
}

impl EventEmitter<QueueItemsAdded> for PlaybackStore {}

impl PlaybackStore {
    pub fn new(
        track_buffered: LatestStream<BridgeTrackBuffered>,
        unanswered: UnansweredCount,
        on_cancel_error: impl Fn(BridgeError) + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            now_playing: cx.new(|_| BridgePlaybackValueState::Stopped),
            values_read_failure: cx.new(|_| None),
            queue_status_read_failure: cx.new(|_| None),
            failure: cx.new(|_| None),
            dismissed_side_pause_prompt_id: None,
            level: None,
            repeating: None,
            queue_status: cx.new(|_| None),
            manual_queue: cx.new(|_| Vec::new()),
            preview: cx.new(|_| BridgePreviewState::Idle),
            media_control: cx.new(|_| None),
            track_line: cx.new(|_| None),
            preview_line: cx.new(|_| None),
            track_buffered,
            upcoming: None,
            opening_upcoming: None,
            unanswered,
            on_cancel_error: Rc::new(on_cancel_error),
        }
    }

    /// What playback is doing to which track, as core's latest value says.
    pub fn now_playing(&self) -> &Entity<BridgePlaybackValueState> {
        &self.now_playing
    }

    /// Why the last read of playback's values failed, until a read returns them again: what plays
    /// is not known meanwhile.
    pub fn values_read_failure(&self) -> &Entity<Option<BridgeError>> {
        &self.values_read_failure
    }

    /// Why the last read of the queue's status failed, until a read returns it again.
    pub fn queue_status_read_failure(&self) -> &Entity<Option<BridgeError>> {
        &self.queue_status_read_failure
    }

    /// Why playback last failed, which the failure alert shows.
    pub fn failure(&self) -> &Entity<Option<BridgePlaybackErrorReason>> {
        &self.failure
    }

    pub fn controls(&self) -> Option<PlaybackControls> {
        Some(PlaybackControls { level: self.level.clone()?, repeating: self.repeating.clone()? })
    }

    /// The volume, mute and repeat mode; `None` until core's first playback value and first queue
    /// status have said them.
    pub fn settings(&self, cx: &App) -> Option<PlaybackSettings> {
        let level = self.level.as_ref()?.read(cx);
        Some(PlaybackSettings {
            volume: level.volume,
            is_muted: level.is_muted,
            repeat_mode: self.repeating.as_ref()?.read(cx).mode.clone(),
        })
    }

    /// The queue's status, which the four reads below take their values from.
    pub fn queue_status(&self) -> &Entity<Option<BridgeQueueStatus>> {
        &self.queue_status
    }

    /// How many entries Up Next holds, as core's queue status counts them.
    pub fn up_next_count(&self, cx: &App) -> u32 {
        self.queue_status.read(cx).as_ref().map_or(0, |status| status.up_next_count)
    }

    /// Whether nothing is to play after the playing track, as core's queue status says; `None`
    /// before core's first queue status.
    pub fn queue_is_empty(&self, cx: &App) -> Option<bool> {
        self.queue_status.read(cx).as_ref().map(|status| status.is_empty)
    }

    /// What's playing from, or `None`. Its tracks are the upcoming list.
    pub fn queue_context<'a>(&self, cx: &'a App) -> Option<&'a BridgePlaybackContext> {
        self.queue_status.read(cx).as_ref()?.context.as_ref()
    }

    /// Whether shuffle is on, which holds with nothing playing: the next play starts shuffled.
    pub fn shuffled(&self, cx: &App) -> bool {
        self.queue_status.read(cx).as_ref().is_some_and(|status| status.shuffled)
    }

    /// The manual lane ("Up next"): explicitly enqueued tracks, drained first.
    pub fn manual_queue(&self) -> &Entity<Vec<BridgeQueueEntry>> {
        &self.manual_queue
    }

    /// What the file preview player holds.
    pub fn preview(&self) -> &Entity<BridgePreviewState> {
        &self.preview
    }

    /// What the system's media controls show.
    pub fn media_control(&self) -> &Entity<Option<BridgeMediaControlPlayback>> {
        &self.media_control
    }

    /// The line the playing track follows, as core's latest timeline says it: `None` until the
    /// track reports a position, and once nothing plays.
    pub fn track_line(&self) -> &Entity<Option<PlaybackLine>> {
        &self.track_line
    }

    /// The line the preview clip follows, as core's latest timeline says it.
    pub fn preview_line(&self) -> &Entity<Option<PlaybackLine>> {
        &self.preview_line
    }

    /// The parts of `track_id` whose bytes this device holds, for the seek bar drawing them; `None`
    /// while no track plays.
    pub fn track_buffered(
        &self,
        track_id: Option<&str>,
    ) -> Option<LatestSource<BridgeTrackBuffered>> {
        track_id.map(|track_id| self.track_buffered.source(track_id))
    }

    pub fn presented_side_pause_prompt<'a>(
        &self,
        cx: &'a App,
    ) -> Option<&'a BridgeSidePausePrompt> {
        side_pause_prompt(self.now_playing.read(cx))
            .filter(|prompt| self.dismissed_side_pause_prompt_id.as_ref() != Some(&prompt.id))
    }

    pub fn dismiss_side_pause_prompt(&mut self, id: String, cx: &mut Context<Self>) {
        self.dismissed_side_pause_prompt_id = Some(id);
        self.now_playing.update(cx, |_, cx| cx.notify());
    }

    /// Take the state core's latest value says. A value with no side-pause prompt ends the pause
    /// the person dismissed a prompt in, so the store forgets that prompt's id, and a later pause at
    /// the same boundary, which carries the same id, shows its prompt again. A value with a
    /// different prompt shows it, since its id is not the dismissed one.
    pub fn apply(&mut self, state: BridgePlaybackValueState, cx: &mut Context<Self>) {
        if side_pause_prompt(&state).is_none() {
            self.dismissed_side_pause_prompt_id = None;
        }
        write(&self.now_playing, state, cx);
        write(&self.values_read_failure, None, cx);
    }

    /// Take the volume and mute core's latest playback value says.
    pub fn apply_level(&mut self, volume: f32, is_muted: bool, cx: &mut Context<Self>) {
        let next = PlaybackLevel { volume, is_muted };
        match &self.level {
            Some(level) => write(level, next, cx),
            None => {
                self.level = Some(cx.new(|_| next));
                cx.notify();
            }
        }
    }

    pub(crate) fn set_failure(
        &mut self,
        failure: Option<BridgePlaybackErrorReason>,
        cx: &mut Context<Self>,
    ) {
        write(&self.failure, failure, cx);
    }

    /// A read of playback's values failed with `error`.
    pub fn fail_values_read(&mut self, error: BridgeError, cx: &mut Context<Self>) {
        write(&self.values_read_failure, Some(error), cx);
    }

    /// Tracks went into Up Next: the queue button's badge shows how many.
    pub fn publish_queue_items_added(&mut self, count: NonZeroU32, cx: &mut Context<Self>) {
        cx.emit(QueueItemsAdded(count));
    }

    /// Take the lines core's latest timeline says.
    pub fn apply_timeline(&mut self, timeline: BridgePlaybackTimeline, cx: &mut Context<Self>) {
        write(&self.track_line, timeline.library.map(PlaybackLine::from), cx);
        write(&self.preview_line, timeline.preview.map(PlaybackLine::from), cx);
    }

    /// Take core's queue status. A status without a context ends the upcoming list: there is no
    /// tail to read.
    pub fn apply_queue_status(&mut self, status: BridgeQueueStatus, cx: &mut Context<Self>) {
        write(&self.queue_status_read_failure, None, cx);
        let next = PlaybackRepeat { mode: status.repeat_mode.clone() };
        match &self.repeating {
            Some(repeating) => write(repeating, next, cx),
            None => {
                self.repeating = Some(cx.new(|_| next));
                cx.notify();
            }
        }
        let has_context = status.context.is_some();
        write(&self.queue_status, Some(status), cx);
        if !has_context {
            drop(self.close_upcoming(cx));
        }
    }

    /// Core could not read its queue status.
    pub fn fail_queue_status_read(&mut self, error: BridgeError, cx: &mut Context<Self>) {
        write(&self.queue_status_read_failure, Some(error), cx);
    }

    /// Take core's Up Next entries.
    pub fn apply_up_next(&mut self, entries: Vec<BridgeQueueEntry>, cx: &mut Context<Self>) {
        write(&self.manual_queue, entries, cx);
    }

    pub(crate) fn apply_preview(&mut self, preview: BridgePreviewState, cx: &mut Context<Self>) {
        write(&self.preview, preview, cx);
    }

    pub(crate) fn apply_media_control(
        &mut self,
        media: BridgeMediaControlPlayback,
        cx: &mut Context<Self>,
    ) {
        write(&self.media_control, Some(media), cx);
    }

    /// The length of the context's tail, from the upcoming list's count; 0 until the list is open
    /// and has answered.
    pub fn upcoming_total(&self, cx: &App) -> usize {
        self.upcoming.as_ref().map_or(0, |upcoming| upcoming.list.read(cx).position_count())
    }

    /// How many of the context's tracks the queue lays out: through the last one delivered
    /// while that is past [`Self::upcoming_total`].
    pub fn upcoming_positions(&self, cx: &App) -> usize {
        self.upcoming.as_ref().map_or(0, |upcoming| upcoming.list.read(cx).stack_position_count())
    }

    /// The upcoming item at `index`, or `None` when it is not read or past the end.
    pub fn upcoming_item<'a>(&self, index: usize, cx: &'a App) -> Option<&'a BridgeQueueEntry> {
        self.upcoming.as_ref()?.list.read(cx).row(index).map(|row| &row.entry)
    }

    /// The play that filled the upcoming rows the list last read; none while
    /// it has read none.
    pub fn upcoming_play(&self, cx: &App) -> Option<i64> {
        self.upcoming.as_ref()?.list.read(cx).delivered().first().map(|row| row.play)
    }

    /// The upcoming rows `visible` are on screen: read the window around them.
    /// `anchor` is the row that stays where it is as rows come or go above it.
    pub fn hold_upcoming(
        &mut self,
        visible: Range<usize>,
        anchor: Option<ListAnchor>,
        cx: &mut Context<Self>,
    ) {
        if let Some(upcoming) = &self.upcoming {
            upcoming.list.update(cx, |list, _| list.set_visible(visible, anchor));
        }
    }

    /// Read the upcoming list around `rows` of its rows from the track at `place`, as the queue
    /// drew it, and keep that track `offset` under the queue's top; keep none with no offset.
    pub fn show_upcoming_top_row(
        &mut self,
        place: DrawnListPlace,
        rows: usize,
        offset: Option<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let Some(upcoming) = &self.upcoming else { return };
        let position = upcoming.list.read(cx).position_of(place);
        let anchor = offset.map(|offset| ListAnchor { position, offset });
        self.hold_upcoming(position..position + rows, anchor, cx);
    }

    /// Keep the upcoming track at `place`, as the queue drew it, where it is, though the queue
    /// has scrolled it off and shows other tracks, `screen` rows of them.
    pub fn keep_upcoming_off_screen_row(
        &mut self,
        place: DrawnListPlace,
        screen: usize,
        cx: &mut Context<Self>,
    ) {
        if let Some(upcoming) = &self.upcoming {
            upcoming
                .list
                .update(cx, |list, _| list.keep_off_screen_row(list.position_of(place), screen));
        }
    }

    /// Where the upcoming list's anchor row is now, and its offset from the top,
    /// once rows that came or went above it moved it.
    pub fn upcoming_anchor_position(&self, cx: &App) -> Option<(usize, Pixels)> {
        self.upcoming.as_ref()?.list.read(cx).anchor_position()
    }

    /// The open upcoming list's name, which changes when a new list replaces it, and how far down
    /// core has moved the rows that list kept, summed since it opened. `None` while none is open.
    pub fn upcoming_moves(&self, cx: &App) -> Option<(EntityId, i64)> {
        let list = &self.upcoming.as_ref()?.list;
        Some((list.entity_id(), list.read(cx).top_row_moved_by()))
    }

    /// Why the store could not read the upcoming list: its first read failed, or a later one did.
    pub fn upcoming_failure<'a>(&self, cx: &'a App) -> Option<&'a BridgeError> {
        let list = self.upcoming.as_ref()?.list.read(cx);
        list.read_error().or(list.initial_error())
    }

    /// Whether the queue has a part of what's playing from to show: a context
    /// plays, and its upcoming list has counted tracks or failed to read.
    pub fn shows_playing_from(&self, cx: &App) -> bool {
        self.queue_context(cx).is_some()
            && (self.upcoming_total(cx) > 0 || self.upcoming_failure(cx).is_some())
    }

    /// Open the upcoming list in the lane's current order, shuffled or not, while a context plays.
    /// The lane keeps showing the list in the other order until the new list's first read returns,
    /// so turning shuffle on or off does not empty the lane.
    pub fn show_upcoming(&mut self, queue: Arc<impl Queue>, cx: &mut Context<Self>) {
        let shuffled = self.shuffled(cx);
        if self.upcoming.as_ref().is_some_and(|upcoming| upcoming.shuffled == shuffled) {
            return;
        }
        self.open_upcoming(queue, cx);
    }

    /// Open the upcoming list again after a failure.
    pub fn retry_upcoming(&mut self, queue: Arc<impl Queue>, cx: &mut Context<Self>) {
        self.open_upcoming(queue, cx);
    }

    /// Stop the upcoming list, and the one still opening, and forget them. The ends are of their
    /// reads, which closing the library waits for.
    pub fn close_upcoming(&mut self, cx: &mut Context<Self>) -> Vec<SubscriptionEnd> {
        let opening = self.opening_upcoming.take().map(|(opening, _)| opening);
        let shown = self.upcoming.take();
        if shown.is_some() {
            cx.notify();
        }
        opening.into_iter().chain(shown).flat_map(|upcoming| upcoming.stop(cx)).collect()
    }

    fn open_upcoming(&mut self, queue: Arc<impl Queue>, cx: &mut Context<Self>) {
        if self.queue_context(cx).is_none() {
            return;
        }
        let shuffled = self.shuffled(cx);
        let queries = queue.upcoming_queries(shuffled);
        let unanswered = self.unanswered.clone();
        let on_cancel_error = self.on_cancel_error.clone();
        // The new list's first read takes in the rows on screen, so that it
        // replaces them whole.
        let shown = self.upcoming.as_ref().map(|shown| shown.list.read(cx).viewport());
        let list = cx.new(|cx| {
            let mut list =
                UpcomingList::new(queries, unanswered, move |error| on_cancel_error(error));
            if let Some(shown) = shown {
                list.set_visible(shown, None);
            }
            list.open(cx);
            list
        });
        let answers = list.read(cx).wait_for_answers();
        let task = cx.spawn(async move |store, app| {
            answers.await;
            store.update_unless_released(app, |store, cx| store.finish_opening(cx));
        });
        let changes = cx.observe(&list, |store, list, cx| {
            // A list still opening holds nothing the store's readers see.
            if store.upcoming.as_ref().is_some_and(|shown| shown.list == list) {
                cx.notify();
            }
        });
        let opening = OpenUpcoming { list, shuffled, _changes: changes };
        if let Some((replaced, _)) = self.opening_upcoming.replace((opening, task)) {
            drop(replaced.stop(cx));
        }
    }

    fn finish_opening(&mut self, cx: &mut Context<Self>) {
        let Some((opened, _)) = self.opening_upcoming.take() else { return };
        if opened.shuffled != self.shuffled(cx) {
            drop(opened.stop(cx));
            return;
        }
        if let Some(replaced) = self.upcoming.replace(opened) {
            drop(replaced.stop(cx));
        }
        cx.notify();
    }
}

/// The upcoming list `show_upcoming` opened: the context's tracks after the playing one, read
/// through one view with a count of its own.
struct OpenUpcoming {
    list: Entity<UpcomingList>,
    /// Whether `list` reads the tracks shuffled.
    shuffled: bool,
    /// Tells the store's observers each change of `list` while it is shown.
    _changes: Subscription,
}

impl OpenUpcoming {
    fn stop(self, cx: &mut App) -> [SubscriptionEnd; 3] {
        self.list.update(cx, |list, _| list.suspend())
    }
}

fn side_pause_prompt(state: &BridgePlaybackValueState) -> Option<&BridgeSidePausePrompt> {
    match state {
        BridgePlaybackValueState::Paused {
            reason: BridgePlaybackPauseReason::SideEnded { prompt },
            ..
        } => Some(prompt),
        _ => None,
    }
}

/// Of the track's and the preview's, the one that keeps the line of `subject`'s kind.
pub(crate) fn line_slot<T>(subject: &PlaybackSubject, track: T, preview: T) -> T {
    match subject {
        PlaybackSubject::Track(_) => track,
        PlaybackSubject::Preview(_) => preview,
    }
}

/// `line` when it is `subject`'s.
pub(crate) fn line_of(
    line: &Option<PlaybackLine>,
    subject: &PlaybackSubject,
) -> Option<PlaybackLine> {
    line.as_ref().filter(|line| &line.subject == subject).cloned()
}

/// Write `value` into `entity`, telling its observers only when it differs.
pub(crate) fn write<V: PartialEq + 'static>(entity: &Entity<V>, value: V, cx: &mut App) {
    entity.update(cx, |shown, cx| {
        if *shown != value {
            *shown = value;
            cx.notify();
        }
    });
}
