use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeError, BridgeLoadingTrack, BridgeNowPlayingDisplay, BridgePlaybackContext,
    BridgePlaybackPauseReason, BridgePlaybackSourceKind, BridgePlaybackValueState,
    BridgePlaybackValues, BridgeQueueStatus, BridgeRemotePlayback, BridgeRepeatMode,
    BridgeSideHeading, BridgeSidePausePrompt,
};
use bae_gpui_bae_kit_services::{
    BridgeListQueries, LibraryListCount, ListViewDelivery, ListViewQuery, NowPlaying,
    PlaybackSettings, PlaybackValueHandler, UpcomingList, UpcomingQueries, UpcomingQueue,
};
use bae_gpui_bae_kit_store::{PulledValues, UnansweredCount};
use bae_gpui_fake_core::{fake_current_track, fake_queue_entry, OwedAnswers, PullQueue};
use bae_gpui_test_support::Settling;
use gpui::{Entity, TestAppContext};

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

fn values(state: BridgePlaybackValueState) -> BridgePlaybackValues {
    BridgePlaybackValues {
        state,
        volume: 0.4,
        is_muted: true,
        remote: BridgeRemotePlayback::Local,
        failure: None,
    }
}

#[test]
fn settings_join_the_status_and_the_level() {
    let mut handler = PlaybackValueHandler::default();
    assert_eq!(handler.settings(), None);
    handler.apply_playback(values(BridgePlaybackValueState::Stopped));
    assert_eq!(handler.settings(), None);
    let mut status = context_status(false);
    status.context = None;
    status.is_empty = true;
    status.has_next = false;
    status.repeat_mode = BridgeRepeatMode::Context;
    handler.apply_queue_status(&status);
    assert_eq!(
        handler.settings(),
        Some(PlaybackSettings {
            volume: 0.4,
            is_muted: true,
            repeat_mode: BridgeRepeatMode::Context,
        }),
    );
}

#[test]
fn a_load_shows_the_next_track() {
    let display = fake_current_track("b").display;
    let loading = BridgePlaybackValueState::Loading {
        track: BridgeLoadingTrack::Unprepared { track_id: "b".into(), display },
        waits_on_storage: false,
    };
    let track = loading.current_track().unwrap();
    assert_eq!(track.id, "b");
    let BridgeNowPlayingDisplay::Library { track } = track.display else {
        panic!("the loading track belongs to the library");
    };
    assert_eq!(track.display.title, "Title b");
    assert!(loading.is_playing());
}

#[test]
fn a_deleted_track_shows_as_removed() {
    let mut track = fake_current_track("a");
    track.display = BridgeNowPlayingDisplay::Removed;
    let playing = BridgePlaybackValueState::Playing { track };
    assert!(playing.is_playing());
    assert!(!playing.waits_for_audio());
    let track = playing.current_track().unwrap();
    assert_eq!(track.id, "a");
    assert!(matches!(track.display, BridgeNowPlayingDisplay::Removed));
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

fn boundary(id: &str, letter: &str) -> BridgePlaybackValues {
    values(BridgePlaybackValueState::Paused {
        track: fake_current_track("track-1"),
        reason: BridgePlaybackPauseReason::SideEnded {
            prompt: BridgeSidePausePrompt {
                id: id.into(),
                ended: BridgeSideHeading::Sided { side_letter: letter.into() },
                countdown: None,
            },
        },
    })
}

#[test]
fn repeated_state_does_not_present_again() {
    let mut handler = PlaybackValueHandler::default();
    handler.apply_playback(boundary("side-pause-1", "A"));
    assert!(handler.presented_side_pause().is_some());
    handler.dismiss_side_pause("side-pause-1");
    handler.apply_playback(boundary("side-pause-1", "A"));
    assert!(handler.presented_side_pause().is_none());
}

#[test]
fn later_pause_presents_again() {
    let mut handler = PlaybackValueHandler::default();
    handler.apply_playback(boundary("side-pause-1", "A"));
    handler.dismiss_side_pause("side-pause-1");
    handler.apply_playback(values(BridgePlaybackValueState::Playing {
        track: fake_current_track("track-1"),
    }));
    handler.apply_playback(boundary("side-pause-1", "A"));
    assert_eq!(handler.presented_side_pause().unwrap().id, "side-pause-1");
}

#[test]
fn another_boundary_presents() {
    let mut handler = PlaybackValueHandler::default();
    handler.apply_playback(boundary("side-pause-1", "A"));
    handler.dismiss_side_pause("side-pause-1");
    handler.apply_playback(boundary("side-pause-2", "B"));
    assert_eq!(handler.presented_side_pause().unwrap().id, "side-pause-2");
}

type Counts = Rc<RefCell<Vec<Arc<PullQueue<LibraryListCount<()>>>>>>;

fn queries(shuffled: bool, line: OwedAnswers, counts: Counts) -> UpcomingQueries {
    let count_line = line.clone();
    BridgeListQueries {
        view: Box::new(move |_, _| {
            let read =
                PullQueue::new(&line, if shuffled { "shuffled rows" } else { "ordered rows" });
            let first = if shuffled { "shuffled-entry" } else { "ordered-entry" };
            read.owe(Ok(ListViewDelivery { start: 0, rows: vec![fake_queue_entry(first)] }));
            Ok(ListViewQuery {
                set_visible: Box::new(|_, _| {}),
                values: PulledValues::map(read, std::convert::identity),
            })
        }),
        count: Box::new(move || {
            let read = PullQueue::new(
                &count_line,
                if shuffled { "shuffled count" } else { "ordered count" },
            );
            counts.borrow_mut().push(read.clone());
            Ok(PulledValues::map(read, std::convert::identity))
        }),
        sections: None,
    }
}

struct QueueFixture {
    line: OwedAnswers,
    settling: Settling,
    unanswered: UnansweredCount,
    counts: Counts,
    orders: Rc<RefCell<Vec<bool>>>,
    queue: UpcomingQueue,
    shown: Option<Entity<UpcomingList>>,
}

impl QueueFixture {
    fn open(shuffled: bool, cx: &TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let settling = cx.update(|cx| Settling::install(cx, line.clone()));
        let unanswered = UnansweredCount::default();
        let counts: Counts = Rc::default();
        let calls = line.clone();
        let outputs = counts.clone();
        let orders = Rc::new(RefCell::new(Vec::new()));
        let starts = orders.clone();
        let queue = UpcomingQueue::new(
            move |shuffled| {
                starts.borrow_mut().push(shuffled);
                queries(shuffled, calls.clone(), outputs.clone())
            },
            |error| panic!("The upcoming queue could not close its read ({error})"),
        );
        let mut fixture = Self { line, settling, unanswered, counts, orders, queue, shown: None };
        cx.update(|cx| fixture.queue.activate(&mut fixture.shown, &fixture.unanswered, cx));
        fixture.status(&context_status(shuffled), cx);
        fixture
    }

    fn status(&mut self, status: &BridgeQueueStatus, cx: &TestAppContext) {
        cx.update(|cx| self.queue.apply_status(status, &mut self.shown, &self.unanswered, cx));
    }

    fn count(&self, read: usize, rows: usize) {
        self.counts.borrow()[read].owe(Ok(LibraryListCount { rows, items: rows, extra: () }));
    }

    fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.unanswered.value()).unwrap();
    }

    fn list(&self) -> &Entity<UpcomingList> {
        self.shown.as_ref().expect("the queue has a context")
    }
}

#[gpui::test]
fn length_and_rows_are_the_lists(cx: &mut TestAppContext) {
    let test = QueueFixture::open(false, cx);
    test.count(0, 3);
    test.settle(cx);
    test.list().read_with(cx, |list, _| {
        assert_eq!(list.position_count(), 3);
        assert_eq!(list.row(0).unwrap().entry_id, "ordered-entry");
        assert!(list.row(1).is_none());
    });
}

#[gpui::test]
fn shuffle_flip_opens_the_other_order(cx: &mut TestAppContext) {
    let mut test = QueueFixture::open(false, cx);
    test.count(0, 3);
    test.settle(cx);
    test.status(&context_status(true), cx);
    test.list().read_with(cx, |list, _| assert_eq!(list.position_count(), 3));
    test.count(1, 1);
    test.settle(cx);
    test.list().read_with(cx, |list, _| {
        assert_eq!(list.position_count(), 1);
        assert_eq!(list.row(0).unwrap().entry_id, "shuffled-entry");
    });
    assert_eq!(&*test.orders.borrow(), &[false, true]);
}

#[gpui::test]
fn no_context_ends_the_list(cx: &mut TestAppContext) {
    let mut test = QueueFixture::open(false, cx);
    test.count(0, 1);
    test.settle(cx);
    let mut no_context = context_status(false);
    no_context.context = None;
    test.status(&no_context, cx);
    test.settle(cx);
    assert!(test.shown.is_none());
    assert!(test.line.snapshot().open_reads.is_empty());
}

#[gpui::test]
fn shuffle_is_cores_mode(cx: &mut TestAppContext) {
    let mut test = QueueFixture::open(true, cx);
    test.count(0, 1);
    test.settle(cx);
    test.status(&context_status(true), cx);
    test.settle(cx);
    assert_eq!(&*test.orders.borrow(), &[true]);
}

#[gpui::test]
fn up_next_is_the_reads_rows(cx: &mut TestAppContext) {
    let test = super::preview_tests::Fixture::open(cx);
    let first = fake_queue_entry("entry-b");
    let mut duplicate = first.clone();
    duplicate.entry_id = "repeat".into();
    let rows = vec![first, duplicate];
    test.queue.owe(Ok(rows.clone()));
    test.settle(cx);
    cx.update(|cx| assert_eq!(test.mirrors.up_next.read(cx).as_ref().unwrap(), &Ok(rows)));
}

#[gpui::test]
fn failed_read_retries(cx: &mut TestAppContext) {
    let test = QueueFixture::open(false, cx);
    test.counts.borrow()[0].owe(Err(BridgeError::config("The ordered count failed")));
    test.settle(cx);
    test.list().read_with(cx, |list, _| assert!(list.initial_error().is_some()));
    test.list().update(cx, |list, cx| list.retry(cx));
    test.count(1, 1);
    test.settle(cx);
    test.list().read_with(cx, |list, _| {
        assert!(list.initial_error().is_none());
        assert_eq!(list.row(0).unwrap().entry_id, "ordered-entry");
    });
}

#[gpui::test]
fn retry_keeps_the_current_order(cx: &mut TestAppContext) {
    let test = QueueFixture::open(true, cx);
    test.counts.borrow()[0].owe(Err(BridgeError::config("The shuffled count failed")));
    test.settle(cx);
    test.list().update(cx, |list, cx| list.retry(cx));
    test.count(1, 1);
    test.settle(cx);
    test.list()
        .read_with(cx, |list, _| assert_eq!(list.row(0).unwrap().entry_id, "shuffled-entry"));
    assert_eq!(&*test.orders.borrow(), &[true]);
}

#[gpui::test]
fn shuffle_flip_drops_the_old_failure(cx: &mut TestAppContext) {
    let mut test = QueueFixture::open(false, cx);
    test.count(0, 3);
    test.settle(cx);
    test.counts.borrow()[0].owe(Err(BridgeError::config("Old queue order failed")));
    cx.run_until_parked();
    assert!(test.line.hand_on_next());
    test.status(&context_status(true), cx);
    test.count(1, 1);
    test.settle(cx);
    test.list().read_with(cx, |list, _| {
        assert!(list.initial_error().is_none());
        assert!(list.read_error().is_none());
    });
}
