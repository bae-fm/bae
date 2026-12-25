use std::{
    cell::RefCell,
    num::NonZeroU32,
    rc::Rc,
    sync::{Arc, Mutex},
};

use bae_gpui_bae_kit::{
    playback_line::PlaybackSubject, BridgeError, BridgeLoadingTrack, BridgeNowPlayingDisplay,
    BridgePlaybackContext, BridgePlaybackPauseReason, BridgePlaybackSourceKind,
    BridgePlaybackTimeline, BridgePlaybackValueState, BridgePlaybackValues, BridgeQueueStatus,
    BridgeRemotePlayback, BridgeRepeatMode, BridgeSideHeading, BridgeSidePausePrompt,
    BridgeTimelinePoint, BridgeTrackBufferedChange,
};
use bae_gpui_bae_kit_services::{
    BridgeListQueries, LibraryListCount, ListViewDelivery, ListViewQuery, NowPlaying,
    PlaybackSettings, PlaybackSources, PlaybackStore, QueueItemsAdded, UpcomingQueries,
};
use bae_gpui_bae_kit_store::{LatestStream, PulledValues, UnansweredCount};
use bae_gpui_fake_core::{
    fake_current_track, fake_queue_entry, FakeQueue, FakeStream, OwedAnswers, PullQueue,
};
use bae_gpui_test_support::Settling;
use gpui::{AppContext, Entity, EntityId, TestAppContext};

use crate::followed_stores::{follow_playback, stopped_sources};

fn context_status(shuffled: bool) -> BridgeQueueStatus {
    BridgeQueueStatus {
        context: Some(BridgePlaybackContext {
            kind: BridgePlaybackSourceKind::Library,
            source_title: None,
        }),
        shuffled,
        repeat_mode: BridgeRepeatMode::Off,
        has_next: true,
        has_previous: false,
        up_next_count: 0,
        is_empty: false,
    }
}

fn no_context_status(shuffled: bool) -> BridgeQueueStatus {
    BridgeQueueStatus { context: None, has_next: false, is_empty: true, ..context_status(shuffled) }
}

fn values(state: BridgePlaybackValueState) -> BridgePlaybackValues {
    BridgePlaybackValues {
        state,
        volume: 0.4,
        is_muted: true,
        remote: BridgeRemotePlayback::Local,
        failure: None,
    }
}

/// A store no read writes into.
fn store(
    line: &OwedAnswers,
    unanswered: &UnansweredCount,
    cx: &TestAppContext,
) -> Entity<PlaybackStore> {
    cx.update(|cx| {
        let (track_buffered, _feed) = LatestStream::track_buffered(
            FakeStream::<BridgeTrackBufferedChange>::new(line, "feed_track_buffered"),
            |error, _| panic!("the buffered feed failed ({error})"),
            cx,
        );
        let unanswered = unanswered.clone();
        cx.new(|cx| {
            PlaybackStore::new(
                track_buffered,
                unanswered,
                |error| panic!("The upcoming list could not close its read ({error})"),
                cx,
            )
        })
    })
}

fn bare_store(cx: &TestAppContext) -> Entity<PlaybackStore> {
    store(&OwedAnswers::default(), &UnansweredCount::default(), cx)
}

#[gpui::test]
fn settings_join_the_status_and_the_level(cx: &mut TestAppContext) {
    let store = bare_store(cx);
    store.read_with(cx, |store, cx| assert_eq!(store.settings(cx), None));
    store.update(cx, |store, cx| store.apply_level(0.4, true, cx));
    store.read_with(cx, |store, cx| assert_eq!(store.settings(cx), None));
    let mut status = no_context_status(false);
    status.repeat_mode = BridgeRepeatMode::Context;
    store.update(cx, |store, cx| store.apply_queue_status(status, cx));
    store.read_with(cx, |store, cx| {
        assert_eq!(
            store.settings(cx),
            Some(PlaybackSettings {
                volume: 0.4,
                is_muted: true,
                repeat_mode: BridgeRepeatMode::Context,
            }),
        );
    });
}

#[gpui::test]
fn a_load_shows_the_next_track(cx: &mut TestAppContext) {
    let store = bare_store(cx);
    let display = fake_current_track("b").display;
    store.update(cx, |store, cx| {
        store.apply(BridgePlaybackValueState::Playing { track: fake_current_track("a") }, cx);
        store.apply(
            BridgePlaybackValueState::Loading {
                track: BridgeLoadingTrack::Unprepared { track_id: "b".into(), display },
                waits_on_storage: false,
            },
            cx,
        );
    });
    store.read_with(cx, |store, cx| {
        let loading = store.now_playing().read(cx);
        let track = loading.current_track().unwrap();
        assert_eq!(track.id, "b");
        let BridgeNowPlayingDisplay::Library { track } = track.display else {
            panic!("the loading track belongs to the library");
        };
        assert_eq!(track.display.title, "Title b");
        assert!(loading.is_playing());
    });
}

#[gpui::test]
fn a_deleted_track_shows_as_removed(cx: &mut TestAppContext) {
    let store = bare_store(cx);
    let mut track = fake_current_track("a");
    store.update(cx, |store, cx| {
        store.apply(BridgePlaybackValueState::Playing { track: track.clone() }, cx);
        track.display = BridgeNowPlayingDisplay::Removed;
        store.apply(BridgePlaybackValueState::Playing { track }, cx);
    });
    store.read_with(cx, |store, cx| {
        let playing = store.now_playing().read(cx);
        assert!(playing.is_playing());
        assert!(!playing.waits_for_audio());
        let track = playing.current_track().unwrap();
        assert_eq!(track.id, "a");
        assert!(matches!(track.display, BridgeNowPlayingDisplay::Removed));
    });
}

#[test]
fn only_a_load_that_waits_shows_the_wait() {
    let track = fake_current_track("a");
    let loading = |waits_on_storage| BridgePlaybackValueState::Loading {
        track: BridgeLoadingTrack::Prepared { track: track.clone() },
        waits_on_storage,
    };
    assert!(loading(true).waits_for_audio());
    assert!(!loading(false).waits_for_audio());
    assert!(!BridgePlaybackValueState::Playing { track: track.clone() }.waits_for_audio());
    assert!(!BridgePlaybackValueState::Paused { track, reason: BridgePlaybackPauseReason::Manual }
        .waits_for_audio());
    assert!(!BridgePlaybackValueState::Stopped.waits_for_audio());
}

#[test]
fn stopped_is_inactive() {
    let stopped = BridgePlaybackValueState::Stopped;
    assert!(stopped.current_track().is_none());
    assert!(!stopped.is_playing());
}

fn prompt(id: &str, letter: &str) -> BridgeSidePausePrompt {
    BridgeSidePausePrompt {
        id: id.into(),
        ended: BridgeSideHeading::Sided { side_letter: letter.into() },
        countdown: None,
    }
}

fn boundary(id: &str, letter: &str) -> BridgePlaybackValueState {
    BridgePlaybackValueState::Paused {
        track: fake_current_track("track-1"),
        reason: BridgePlaybackPauseReason::SideEnded { prompt: prompt(id, letter) },
    }
}

fn apply(store: &Entity<PlaybackStore>, state: BridgePlaybackValueState, cx: &mut TestAppContext) {
    store.update(cx, |store, cx| store.apply(state, cx));
}

fn dismiss(store: &Entity<PlaybackStore>, id: &str, cx: &mut TestAppContext) {
    store.update(cx, |store, cx| store.dismiss_side_pause_prompt(id.into(), cx));
}

fn presented(store: &Entity<PlaybackStore>, cx: &TestAppContext) -> Option<String> {
    store.read_with(cx, |store, cx| {
        store.presented_side_pause_prompt(cx).map(|prompt| prompt.id.clone())
    })
}

#[gpui::test]
fn repeated_state_does_not_present_again(cx: &mut TestAppContext) {
    let store = bare_store(cx);
    apply(&store, boundary("side-pause-1", "A"), cx);
    assert_eq!(presented(&store, cx).as_deref(), Some("side-pause-1"));
    dismiss(&store, "side-pause-1", cx);
    apply(&store, boundary("side-pause-1", "A"), cx);
    assert_eq!(presented(&store, cx), None);
}

#[gpui::test]
fn later_pause_presents_again(cx: &mut TestAppContext) {
    let store = bare_store(cx);
    apply(&store, boundary("side-pause-1", "A"), cx);
    dismiss(&store, "side-pause-1", cx);
    apply(&store, BridgePlaybackValueState::Playing { track: fake_current_track("track-1") }, cx);
    apply(&store, boundary("side-pause-1", "A"), cx);
    assert_eq!(presented(&store, cx).as_deref(), Some("side-pause-1"));
}

#[gpui::test]
fn another_boundary_presents(cx: &mut TestAppContext) {
    let store = bare_store(cx);
    apply(&store, boundary("side-pause-1", "A"), cx);
    dismiss(&store, "side-pause-1", cx);
    apply(&store, boundary("side-pause-2", "B"), cx);
    assert_eq!(presented(&store, cx).as_deref(), Some("side-pause-2"));
}

type Counts = Arc<Mutex<Vec<Arc<PullQueue<LibraryListCount<()>>>>>>;
/// The first and last row each upcoming window was moved to.
type Windows = Arc<Mutex<Vec<(u64, u64)>>>;

fn queries(shuffled: bool, line: OwedAnswers, counts: Counts, windows: Windows) -> UpcomingQueries {
    let count_line = line.clone();
    BridgeListQueries {
        view: Box::new(move |_, _| {
            let windows = windows.clone();
            let read =
                PullQueue::new(&line, if shuffled { "shuffled rows" } else { "ordered rows" });
            let first = if shuffled { "shuffled-entry" } else { "ordered-entry" };
            read.owe(Ok(ListViewDelivery {
                start: 0,
                rows: vec![fake_queue_entry(first)],
                marked: Vec::new(),
                groups: Vec::new(),
            }));
            Ok(ListViewQuery {
                set_marks: Box::new(|_| {}),
                set_visible: Box::new(move |first, last| {
                    windows.lock().unwrap().push((first, last));
                }),
                values: PulledValues::map(read, std::convert::identity),
            })
        }),
        count: Box::new(move || {
            let read = PullQueue::new(
                &count_line,
                if shuffled { "shuffled count" } else { "ordered count" },
            );
            counts.lock().unwrap().push(read.clone());
            Ok(PulledValues::map(read, std::convert::identity))
        }),
        sections: None,
    }
}

/// A store with a playing context, whose upcoming lists answer their rows at once and their counts
/// when a test says.
struct QueueFixture {
    line: OwedAnswers,
    settling: Settling,
    unanswered: UnansweredCount,
    counts: Counts,
    windows: Windows,
    queue: Arc<FakeQueue>,
    store: Entity<PlaybackStore>,
}

impl QueueFixture {
    fn open(shuffled: bool, cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let settling = cx.update(|cx| Settling::install(cx, line.clone()));
        let unanswered = UnansweredCount::default();
        let counts = Counts::default();
        let calls = line.clone();
        let outputs = counts.clone();
        let windows = Windows::default();
        let moved = windows.clone();
        let queue = Arc::new(FakeQueue {
            line: line.clone(),
            upcoming: Some(Box::new(move |shuffled| {
                queries(shuffled, calls.clone(), outputs.clone(), moved.clone())
            })),
            ..Default::default()
        });
        let store = store(&line, &unanswered, cx);
        let fixture = Self { line, settling, unanswered, counts, windows, queue, store };
        fixture.status(context_status(shuffled), cx);
        fixture.show(cx);
        fixture
    }

    fn status(&self, status: BridgeQueueStatus, cx: &mut TestAppContext) {
        self.store.update(cx, |store, cx| store.apply_queue_status(status, cx));
    }

    fn show(&self, cx: &mut TestAppContext) {
        let queue = self.queue.clone();
        self.store.update(cx, |store, cx| store.show_upcoming(queue, cx));
    }

    fn retry(&self, cx: &mut TestAppContext) {
        let queue = self.queue.clone();
        self.store.update(cx, |store, cx| store.retry_upcoming(queue, cx));
    }

    fn count(&self, read: usize, rows: usize) {
        self.counts.lock().unwrap()[read].owe(Ok(LibraryListCount {
            rows,
            items: rows,
            extra: (),
        }));
    }

    fn fail_count(&self, read: usize, detail: &str) {
        self.counts.lock().unwrap()[read].owe(Err(BridgeError::config(detail)));
    }

    fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.unanswered.value()).unwrap();
    }

    /// Whether each upcoming list the store opened reads shuffled, in order.
    fn orders(&self) -> Vec<bool> {
        let calls = self.line.calls().into_iter();
        calls
            .filter(|call| call.name == "upcoming_queries")
            .map(|call| call.arguments.parse().unwrap())
            .collect()
    }

    fn list_id(&self, cx: &TestAppContext) -> Option<EntityId> {
        self.store.read_with(cx, |store, _| store.upcoming_epoch())
    }

    fn total(&self, cx: &TestAppContext) -> usize {
        self.store.read_with(cx, |store, cx| store.upcoming_total(cx))
    }

    fn entry(&self, index: usize, cx: &TestAppContext) -> Option<String> {
        self.store.read_with(cx, |store, cx| {
            store.upcoming_item(index, cx).map(|entry| entry.entry_id.clone())
        })
    }

    fn failed(&self, cx: &TestAppContext) -> bool {
        self.store.read_with(cx, |store, cx| store.upcoming_failure(cx).is_some())
    }
}

#[gpui::test]
fn length_and_rows_are_the_lists(cx: &mut TestAppContext) {
    let test = QueueFixture::open(false, cx);
    test.count(0, 3);
    test.settle(cx);
    assert_eq!(test.total(cx), 3);
    assert_eq!(test.entry(0, cx).as_deref(), Some("ordered-entry"));
    assert_eq!(test.entry(1, cx), None);
    test.count(0, 5);
    test.settle(cx);
    assert_eq!(test.total(cx), 5);
    assert_eq!(test.orders(), [false]);
}

#[gpui::test]
fn held_rows_move_the_window(cx: &mut TestAppContext) {
    let test = QueueFixture::open(false, cx);
    test.count(0, 300);
    test.settle(cx);
    test.store.update(cx, |store, cx| store.hold_upcoming(100..120, None, cx));
    assert_eq!(test.windows.lock().unwrap().last(), Some(&(100, 119)));
}

#[gpui::test]
fn shuffle_flip_opens_the_other_order(cx: &mut TestAppContext) {
    let test = QueueFixture::open(false, cx);
    test.count(0, 3);
    test.settle(cx);
    let first = test.list_id(cx);
    test.status(context_status(true), cx);
    test.show(cx);
    cx.run_until_parked();
    assert_eq!(test.list_id(cx), first, "the first list stays until the new one answers");
    assert_eq!(test.total(cx), 3);
    test.count(1, 1);
    test.settle(cx);
    assert_ne!(test.list_id(cx), first);
    assert_eq!(test.total(cx), 1);
    assert_eq!(test.entry(0, cx).as_deref(), Some("shuffled-entry"));
    assert_eq!(test.orders(), [false, true]);
}

#[gpui::test]
fn no_context_ends_the_list(cx: &mut TestAppContext) {
    let test = QueueFixture::open(false, cx);
    test.count(0, 1);
    test.settle(cx);
    test.status(no_context_status(false), cx);
    test.settle(cx);
    assert_eq!(test.list_id(cx), None);
    assert!(test.line.snapshot().open_reads.is_empty());
    test.status(context_status(false), cx);
    test.show(cx);
    test.count(1, 1);
    test.settle(cx);
    assert_eq!(test.total(cx), 1);
}

#[gpui::test]
fn shuffle_is_cores_mode(cx: &mut TestAppContext) {
    let store = bare_store(cx);
    store.update(cx, |store, cx| store.apply_queue_status(no_context_status(true), cx));
    store.read_with(cx, |store, cx| {
        assert_eq!(store.queue_context(cx), None);
        assert!(store.shuffled(cx));
    });
}

#[gpui::test]
fn the_open_order_is_not_opened_again(cx: &mut TestAppContext) {
    let test = QueueFixture::open(true, cx);
    test.count(0, 1);
    test.settle(cx);
    test.status(context_status(true), cx);
    test.show(cx);
    test.settle(cx);
    assert_eq!(test.orders(), [true]);
}

#[gpui::test]
fn up_next_is_the_reads_rows(cx: &mut TestAppContext) {
    let store = bare_store(cx);
    for rows in [vec![fake_queue_entry("a")], vec![fake_queue_entry("a"), fake_queue_entry("b")]] {
        store.update(cx, |store, cx| store.apply_up_next(rows.clone(), cx));
        store.read_with(cx, |store, cx| assert_eq!(store.manual_queue().read(cx), &rows));
    }
}

#[gpui::test]
fn failed_read_retries(cx: &mut TestAppContext) {
    let test = QueueFixture::open(false, cx);
    test.fail_count(0, "The ordered count failed");
    test.settle(cx);
    assert!(test.failed(cx));
    test.retry(cx);
    test.count(1, 1);
    test.settle(cx);
    assert!(!test.failed(cx));
    assert_eq!(test.entry(0, cx).as_deref(), Some("ordered-entry"));
}

#[gpui::test]
fn retry_keeps_the_current_order(cx: &mut TestAppContext) {
    let test = QueueFixture::open(false, cx);
    test.count(0, 1);
    test.settle(cx);
    let first = test.list_id(cx);
    test.status(context_status(true), cx);
    test.retry(cx);
    cx.run_until_parked();
    test.status(context_status(false), cx);
    test.show(cx);
    test.count(1, 1);
    test.settle(cx);
    assert_eq!(test.list_id(cx), first);
    assert_eq!(test.entry(0, cx).as_deref(), Some("ordered-entry"));
    assert_eq!(test.orders(), [false, true]);
}

#[gpui::test]
fn shuffle_flip_drops_the_old_failure(cx: &mut TestAppContext) {
    let test = QueueFixture::open(false, cx);
    test.count(0, 3);
    test.settle(cx);
    test.fail_count(0, "Old queue order failed");
    cx.run_until_parked();
    assert!(test.line.hand_on_next());
    test.settle(cx);
    assert!(test.failed(cx));
    test.status(context_status(true), cx);
    test.show(cx);
    test.count(1, 1);
    test.settle(cx);
    assert!(!test.failed(cx));
}

#[gpui::test]
fn added_queue_items_are_an_event(cx: &mut TestAppContext) {
    let store = bare_store(cx);
    let added = Rc::new(RefCell::new(Vec::new()));
    let heard = added.clone();
    let _subscription = cx.update(|cx| {
        cx.subscribe(&store, move |_, event: &QueueItemsAdded, _| heard.borrow_mut().push(*event))
    });
    let two = NonZeroU32::new(2).unwrap();
    store.update(cx, |store, cx| store.publish_queue_items_added(two, cx));
    assert_eq!(*added.borrow(), [QueueItemsAdded(two)]);
}

#[gpui::test]
fn a_volume_change_notifies_no_observer_of_the_queue(cx: &mut TestAppContext) {
    let store = bare_store(cx);
    store.update(cx, |store, cx| {
        store.apply_level(0.4, false, cx);
        store.apply_queue_status(context_status(false), cx);
    });
    let queue = Rc::new(RefCell::new(0));
    let level = Rc::new(RefCell::new(0));
    let _subscriptions = cx.update(|cx| {
        let shown = store.read(cx);
        let manual_queue = shown.manual_queue().clone();
        let status = shown.queue_status().clone();
        let volume = shown.controls().expect("both have answered").level;
        let [from_queue, from_status, from_store] = [queue.clone(), queue.clone(), queue.clone()];
        let from_level = level.clone();
        [
            cx.observe(&manual_queue, move |_, _| *from_queue.borrow_mut() += 1),
            cx.observe(&status, move |_, _| *from_status.borrow_mut() += 1),
            cx.observe(&store, move |_, _| *from_store.borrow_mut() += 1),
            cx.observe(&volume, move |_, _| *from_level.borrow_mut() += 1),
        ]
    });
    store.update(cx, |store, cx| store.apply_level(0.6, false, cx));
    cx.run_until_parked();
    assert_eq!((*level.borrow(), *queue.borrow()), (1, 0));
}

fn timeline(track: &str, position_ms: i64) -> BridgePlaybackTimeline {
    BridgePlaybackTimeline {
        library: Some(BridgeTimelinePoint {
            track_id: track.into(),
            position_ms,
            duration_ms: Some(180_000),
            moving: true,
            at_ms: 0,
            seeks: 0,
        }),
        preview: None,
    }
}

#[gpui::test]
fn a_line_follower_hears_its_own_tracks_line(cx: &mut TestAppContext) {
    let store = bare_store(cx);
    let heard = Rc::new(RefCell::new(Vec::new()));
    let lines = heard.clone();
    let _leaf = cx.update(|cx| {
        cx.new(|cx| {
            let (initial, subscription) = PlaybackStore::follow_line(
                &store,
                PlaybackSubject::Track("a".into()),
                move |_, line, _| lines.borrow_mut().push(line.map(|line| line.position_ms)),
                cx,
            );
            assert_eq!(initial, None);
            subscription
        })
    });
    for next in [timeline("a", 1_000), timeline("a", 1_000), timeline("b", 0), timeline("b", 500)] {
        store.update(cx, |store, cx| store.apply_timeline(next, cx));
        cx.run_until_parked();
    }
    assert_eq!(*heard.borrow(), [Some(1_000), None]);
}

#[gpui::test]
fn a_failed_read_keeps_the_last_value(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let unanswered = UnansweredCount::default();
    let read = PullQueue::new(&line, "subscribe_playback_values");
    let playing = BridgePlaybackValueState::Playing { track: fake_current_track("a") };
    read.owe(Ok(values(playing.clone())));
    let sources = PlaybackSources {
        values: PulledValues::map(read.clone(), std::convert::identity),
        ..stopped_sources()
    };
    let failures = Rc::new(RefCell::new(Vec::new()));
    let followed = cx.update(|cx| {
        let followed = follow_playback(sources, &line, &unanswered, |_, _, _| {}, cx);
        let failure = followed.stores.playback.read(cx).values_read_failure().clone();
        let seen = failures.clone();
        cx.observe(&failure, move |failure, cx| seen.borrow_mut().push(failure.read(cx).clone()))
            .detach();
        followed
    });
    settling.wait(cx, |_| unanswered.value()).unwrap();
    let failed = BridgeError::config("The playback read failed");
    read.owe(Err(failed.clone()));
    settling.wait(cx, |_| unanswered.value()).unwrap();
    followed.stores.playback.read_with(cx, |store, cx| {
        assert_eq!(store.now_playing().read(cx), &playing);
        assert_eq!(store.values_read_failure().read(cx), &Some(failed.clone()));
    });
    read.owe(Ok(values(playing.clone())));
    settling.wait(cx, |_| unanswered.value()).unwrap();
    assert_eq!(*failures.borrow(), [Some(failed), None]);
}
