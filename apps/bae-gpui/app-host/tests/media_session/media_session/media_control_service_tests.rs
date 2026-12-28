use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::Arc,
};

use bae_gpui_bae_kit::{
    playback_line::PlaybackLine, BridgeCoverImageSource, BridgeError, BridgeImageRef,
    BridgeLibraryImageType, BridgeLoadingTrack, BridgeMediaControlPlayback,
    BridgeNowPlayingDisplay, BridgePictureFit, BridgePlaybackPauseReason, BridgePlaybackTimeline,
    BridgePlaybackValueState, BridgePreviewTarget, BridgePreviewTimelinePoint, BridgeQueueStatus,
    BridgeRepeatMode, BridgeTimelinePoint,
};
use bae_gpui_bae_kit_services::{
    media_session::{
        MediaCommand, MediaControlService, MediaEvent, MediaMetadata, MediaOccurrences,
        MediaPublication, MediaSession,
    },
    ImageStore, PlaybackSources,
};
use bae_gpui_bae_kit_store::{PulledValues, UnansweredCount};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{
    fake_current_track, FakeImages, FakePlayback, FakePreviewAudio, OwedAnswers, PullQueue,
    RecordedCall,
};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{Entity, TestAppContext};

use crate::followed_stores::{follow_playback, no_failure, stopped_sources, Followed};

const START: i64 = 1_000_000_000;

pub(super) fn track(id: &str, paused: bool) -> BridgeMediaControlPlayback {
    let mut track = fake_current_track(id);
    track.track.duration_ms = Some(200_000);
    let state = if paused {
        BridgePlaybackValueState::Paused { track, reason: BridgePlaybackPauseReason::Manual }
    } else {
        BridgePlaybackValueState::Playing { track }
    };
    BridgeMediaControlPlayback::Library { state }
}

fn preview(is_playing: bool) -> BridgeMediaControlPlayback {
    BridgeMediaControlPlayback::Preview {
        target: BridgePreviewTarget {
            path: b"/tmp/Preview Track.flac".to_vec(),
            name: "Preview Track.flac".into(),
            start_sample: 0,
            end_sample: None,
        },
        duration_ms: 120_000,
        is_playing,
    }
}

pub(super) fn line(id: &str, position_ms: i64, at_ms: i64, moving: bool) -> BridgePlaybackTimeline {
    BridgePlaybackTimeline {
        library: Some(BridgeTimelinePoint {
            track_id: id.into(),
            position_ms,
            duration_ms: Some(200_000),
            moving,
            at_ms: START + at_ms,
            seeks: 0,
        }),
        preview: None,
    }
}

/// Give `service` the lines `timeline` says, as the playback store does.
fn apply_timeline(
    service: &mut MediaControlService,
    timeline: BridgePlaybackTimeline,
    now_ms: i64,
) -> bool {
    service.apply_timeline(
        timeline.library.map(PlaybackLine::from),
        timeline.preview.map(PlaybackLine::from),
        now_ms,
    )
}

/// The title of the library track that `metadata` describes.
pub(super) fn title(metadata: &MediaMetadata) -> &str {
    let MediaMetadata::Library { title, .. } = metadata else {
        panic!("no library track plays: {metadata:?}");
    };
    title
}

#[test]
fn position_before_its_track_shows_with_the_track() {
    let mut service = MediaControlService::default();
    service.apply_media(track("track-1", false), START);
    assert!(!apply_timeline(&mut service, line("track-2", 30_000, 0, true), START));
    assert_eq!(service.current().unwrap().position, None);

    service.apply_media(track("track-2", false), START);
    assert_eq!(service.current().unwrap().position.unwrap().position_ms, 30_000);
}

#[test]
fn preview_owns_now_playing_only_while_active() {
    let mut service = MediaControlService::default();
    service.apply_media(preview(true), START);
    let clip = MediaMetadata::Preview { name: "Preview Track.flac".into() };
    assert_eq!(service.current().unwrap().metadata, clip);

    service.apply_media(track("track-1", false), START);
    assert_eq!(title(&service.current().unwrap().metadata), "Title track-1");
}

#[test]
fn unknown_duration_disables_scrubber() {
    let mut service = MediaControlService::default();
    service.apply_media(track("track-1", false), START);
    apply_timeline(&mut service, line("track-1", 5_000, 0, true), START);
    assert_eq!(service.current().unwrap().duration_ms, Some(200_000));

    let mut timeline = line("track-1", 6_000, 0, true);
    timeline.library.as_mut().unwrap().duration_ms = None;
    apply_timeline(&mut service, timeline, START);
    let shown = service.current().unwrap();
    assert_eq!(shown.position.unwrap().position_ms, 6_000);
    assert_eq!(shown.duration_ms, None);
}

#[test]
fn preview_after_clear_reenables_scrubber() {
    let mut service = MediaControlService::default();
    service.apply_media(track("track-1", false), START);
    service.apply_media(
        BridgeMediaControlPlayback::Library { state: BridgePlaybackValueState::Stopped },
        START,
    );
    assert!(service.current().is_none());
    service.apply_media(preview(true), START);
    assert_eq!(service.current().unwrap().duration_ms, Some(120_000));
}

#[test]
fn a_pregap_stands_until_the_track_starts() {
    let mut service = MediaControlService::default();
    service.apply_media(track("track-1", false), START);
    apply_timeline(&mut service, line("track-1", -3_000, 0, true), START);
    let position = service.current().unwrap().position.unwrap();
    assert_eq!(position.position_ms, 0);
    assert!(!position.moving);
    assert!(!service.apply_media(track("track-1", false), START + 1_500));

    assert!(apply_timeline(&mut service, line("track-1", 0, 3_000, true), START + 3_000));
    let position = service.current().unwrap().position.unwrap();
    assert_eq!(position.position_ms, 0);
    assert!(position.moving);
}

#[test]
fn each_line_is_written() {
    let mut service = MediaControlService::default();
    service.apply_media(track("track-1", false), START);
    assert!(apply_timeline(&mut service, line("track-1", 10_000, 0, true), START));
    let first = service.current().unwrap().position.unwrap();
    assert_eq!(first.position_ms, 10_000);
    assert!(!service.apply_media(track("track-1", false), START + 200));
    assert_eq!(service.current().unwrap().position, Some(first));

    assert!(apply_timeline(&mut service, line("track-1", 4_000, 400, true), START + 400));
    assert_eq!(service.current().unwrap().position.unwrap().position_ms, 4_000);
    assert!(apply_timeline(&mut service, line("track-1", 8_000, 400, true), START + 900));
    assert_eq!(service.current().unwrap().position.unwrap().position_ms, 8_500);
}

fn loading(id: &str) -> BridgeMediaControlPlayback {
    let mut track = fake_current_track(id);
    track.track.duration_ms = Some(200_000);
    BridgeMediaControlPlayback::Library {
        state: BridgePlaybackValueState::Loading {
            track: BridgeLoadingTrack::Prepared { track },
            waits_on_storage: false,
        },
    }
}

/// Core tells the line and the value that says the track loads on separate reads, so the line of
/// a reload can arrive first. Core tells that line once.
#[test]
fn a_reloads_line_can_arrive_before_the_value_that_says_it_loads() {
    let mut service = MediaControlService::default();
    service.apply_media(track("track-1", true), START);
    apply_timeline(&mut service, line("track-1", 60_000, 0, false), START);
    let paused = service.current().unwrap().occurrence;

    service.apply_media(loading("track-1"), START + 1_000);

    let shown = service.current().unwrap();
    assert_ne!(shown.occurrence, paused);
    assert_eq!(shown.position.map(|position| position.position_ms), Some(60_000));
}

/// A track stopped and played again: the new play's line can arrive before the value that says
/// playback stopped.
#[test]
fn a_new_plays_line_can_arrive_before_the_value_that_says_playback_stopped() {
    let mut service = MediaControlService::default();
    service.apply_media(track("track-1", false), START);
    apply_timeline(&mut service, line("track-1", 60_000, 0, true), START);
    apply_timeline(&mut service, line("track-1", 0, 1_000, false), START + 1_000);

    let stopped = BridgePlaybackValueState::Stopped;
    service.apply_media(BridgeMediaControlPlayback::Library { state: stopped }, START + 1_000);
    service.apply_media(loading("track-1"), START + 1_000);

    let shown = service.current().unwrap();
    assert_eq!(shown.position.map(|position| position.position_ms), Some(0));
}

#[test]
fn pausing_writes_the_elapsed_time_where_playback_paused() {
    let mut service = MediaControlService::default();
    service.apply_media(track("track-1", false), START);
    apply_timeline(&mut service, line("track-1", 10_000, 0, true), START);
    assert!(service.apply_media(track("track-1", true), START + 2_000));
    let position = service.current().unwrap().position.unwrap();
    assert_eq!(position.position_ms, 12_000);
    assert!(!position.moving);
}

#[test]
fn preview_skip_stops_the_preview_before_a_later_library_skip() {
    let mut service = MediaControlService::default();
    let calls = OwedAnswers::default();
    let playback = FakePlayback { line: calls.clone(), ..Default::default() };
    let preview_audio = FakePreviewAudio { line: calls.clone(), ..Default::default() };
    service.apply_queue(&BridgeQueueStatus {
        context: None,
        shuffled: false,
        repeat_mode: BridgeRepeatMode::Off,
        has_next: true,
        has_previous: false,
        is_empty: false,
    });
    service.apply_media(preview(false), START);
    let preview = service.current().unwrap().occurrence;
    service.command(preview, MediaCommand::Next, &playback, &preview_audio, START);
    service.command(preview, MediaCommand::Next, &playback, &preview_audio, START);
    assert_eq!(calls.calls(), [RecordedCall::new("preview_stop", "")]);

    service.apply_media(track("track-1", false), START);
    let library = service.current().unwrap().occurrence;
    service.command(preview, MediaCommand::Next, &playback, &preview_audio, START);
    service.command(library, MediaCommand::Next, &playback, &preview_audio, START);
    assert_eq!(
        calls.calls(),
        [RecordedCall::new("preview_stop", ""), RecordedCall::new("next_track", "")]
    );
}

fn preview_line(other: bool) -> BridgePlaybackTimeline {
    let BridgeMediaControlPlayback::Preview { mut target, .. } = preview(true) else {
        unreachable!("the fixture describes a preview");
    };
    if other {
        target.path = b"/tmp/Other Track.flac".to_vec();
        target.name = "Other Track.flac".into();
    }
    BridgePlaybackTimeline {
        library: None,
        preview: Some(BridgePreviewTimelinePoint {
            target,
            position_ms: 45_000,
            duration_ms: 120_000,
            moving: true,
            at_ms: START,
            seeks: 0,
        }),
    }
}

#[test]
fn pausing_a_preview_keeps_its_elapsed_time() {
    let mut service = MediaControlService::default();
    service.apply_media(preview(true), START);
    apply_timeline(&mut service, preview_line(false), START);
    assert_eq!(service.current().unwrap().position.unwrap().position_ms, 45_000);

    assert!(service.apply_media(preview(false), START));
    let position = service.current().unwrap().position.unwrap();
    assert_eq!(position.position_ms, 45_000);
    assert!(!position.moving);
}

#[test]
fn another_clips_position_is_not_shown() {
    let mut service = MediaControlService::default();
    service.apply_media(preview(true), START);
    assert!(!apply_timeline(&mut service, preview_line(true), START));
    assert_eq!(service.current().unwrap().position, None);
}

#[test]
fn a_seek_past_a_previews_end_reaches_core_as_it_is() {
    let mut service = MediaControlService::default();
    let calls = OwedAnswers::default();
    let playback = FakePlayback { line: calls.clone(), ..Default::default() };
    let preview_audio = FakePreviewAudio { line: calls.clone(), ..Default::default() };
    service.apply_media(preview(false), START);
    let occurrence = service.current().unwrap().occurrence;
    let past_the_end = MediaCommand::SeekToMicros(130_000_000);
    service.command(occurrence, past_the_end, &playback, &preview_audio, START);
    assert_eq!(calls.calls(), [RecordedCall::new("preview_seek_by_ratio", "1.0833333333333333")]);
}

#[test]
fn a_skip_before_the_position_is_known_seeks_nowhere() {
    let mut service = MediaControlService::default();
    let calls = OwedAnswers::default();
    let playback = FakePlayback { line: calls.clone(), ..Default::default() };
    let preview_audio = FakePreviewAudio { line: calls.clone(), ..Default::default() };
    service.apply_media(track("track-1", false), START);
    let occurrence = service.current().unwrap().occurrence;
    let skip = MediaCommand::SeekByMicros(10_000_000);
    service.command(occurrence, skip, &playback, &preview_audio, START);
    assert_eq!(calls.calls(), []);

    apply_timeline(&mut service, line("track-1", 30_000, 0, true), START);
    service.command(occurrence, skip, &playback, &preview_audio, START);
    assert_eq!(calls.calls(), [RecordedCall::new("seek_by_ratio", "0.2")]);
}

#[test]
fn remote_pause_and_play_set_the_state_asked() {
    let mut service = MediaControlService::default();
    let calls = OwedAnswers::default();
    let playback = FakePlayback { line: calls.clone(), ..Default::default() };
    let preview_audio = FakePreviewAudio { line: calls.clone(), ..Default::default() };
    service.apply_media(preview(false), START);
    let occurrence = service.current().unwrap().occurrence;
    service.command(occurrence, MediaCommand::Pause, &playback, &preview_audio, START);
    service.command(occurrence, MediaCommand::Pause, &playback, &preview_audio, START);
    service.command(occurrence, MediaCommand::Play, &playback, &preview_audio, START);
    service.apply_media(track("track-1", false), START);
    let occurrence = service.current().unwrap().occurrence;
    service.command(occurrence, MediaCommand::Pause, &playback, &preview_audio, START);
    service.command(occurrence, MediaCommand::Play, &playback, &preview_audio, START);

    assert_eq!(
        calls.calls(),
        [
            RecordedCall::new("preview_set_paused", "true"),
            RecordedCall::new("preview_set_paused", "true"),
            RecordedCall::new("preview_set_paused", "false"),
            RecordedCall::new("pause", ""),
            RecordedCall::new("resume", ""),
        ],
    );
}

pub(super) struct LiveCase {
    line: OwedAnswers,
    images: Arc<FakeImages>,
    store: ImageStore<FakeImages>,
    pub(super) read: Arc<PullQueue<BridgeMediaControlPlayback>>,
    pub(super) timeline: Arc<PullQueue<BridgePlaybackTimeline>>,
    unanswered: UnansweredCount,
    followed: Followed,
    settling: Settling,
    work: ViewWorkCounter,
    clock: Rc<Cell<i64>>,
    occurrences: MediaOccurrences,
}

impl LiveCase {
    pub(super) fn new(cx: &TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let images = Arc::new(FakeImages::new(line.clone()));
        let store = ImageStore::new(images.clone(), cx.executor());
        let read = PullQueue::new(&line, "subscribe_media_control");
        let timeline = PullQueue::new(&line, "subscribe_playback_timeline");
        read.owe(Ok(BridgeMediaControlPlayback::Library {
            state: BridgePlaybackValueState::Stopped,
        }));
        timeline.owe(Ok(BridgePlaybackTimeline { library: None, preview: None }));
        let unanswered = UnansweredCount::default();
        let (settling, work, followed) = cx.update(|cx| {
            let settling = Settling::install(cx, line.clone());
            let work = ViewWorkCounter::install(cx);
            let sources = PlaybackSources {
                media_control: PulledValues::map(read.clone(), std::convert::identity),
                timeline: PulledValues::map(timeline.clone(), std::convert::identity),
                ..stopped_sources()
            };
            let followed = follow_playback(sources, &line, &unanswered, no_failure, cx);
            (settling, work, followed)
        });
        Self {
            line,
            images,
            store,
            read,
            timeline,
            unanswered,
            followed,
            settling,
            work,
            clock: Rc::new(Cell::new(START)),
            occurrences: MediaOccurrences::default(),
        }
    }

    pub(super) fn connect(
        &self,
        cx: &TestAppContext,
        published: Rc<RefCell<Vec<MediaPublication>>>,
        events: async_channel::Receiver<MediaEvent>,
    ) -> Entity<MediaSession> {
        let clock = self.clock.clone();
        let playback = Arc::new(FakePlayback { line: self.line.clone(), ..Default::default() });
        let preview_audio =
            Arc::new(FakePreviewAudio { line: self.line.clone(), ..Default::default() });
        cx.update(|cx| {
            MediaSession::follow_with_clock(
                &self.followed.stores.playback,
                self.store.clone(),
                playback,
                preview_audio,
                self.occurrences.clone(),
                events,
                move |publication, _| published.borrow_mut().push(publication),
                |_| panic!("the desktop did not request window activation"),
                |error, _| panic!("media session failed: {error}"),
                move || clock.get(),
                cx,
            )
        })
    }

    pub(super) fn settle(&self, cx: &TestAppContext) {
        self.settling
            .wait(cx, |_| self.unanswered.value() + self.store.unanswered_images())
            .unwrap();
        WorkBudget::discrete("Publish system media controls")
            .allow_draws(0, "The media session opens no window")
            .check(&self.work.take())
            .unwrap();
    }
}

fn covered_track(art: BridgeImageRef) -> BridgeMediaControlPlayback {
    let mut track = fake_current_track("track-1");
    if let BridgeNowPlayingDisplay::Library { track } = &mut track.display {
        track.display.cover_image = Some(art);
    }
    BridgeMediaControlPlayback::Library { state: BridgePlaybackValueState::Playing { track } }
}

#[gpui::test]
fn idle_preview_keeps_library_now_playing(cx: &mut TestAppContext) {
    let fixture = LiveCase::new(cx);
    let published = Rc::new(RefCell::new(Vec::new()));
    let (_events, receive) = async_channel::unbounded();
    let _session = fixture.connect(cx, published.clone(), receive);
    fixture.settle(cx);

    fixture.read.owe(Ok(track("track-1", false)));
    fixture.timeline.owe(Ok(line("track-1", 30_000, 0, true)));
    fixture.settle(cx);

    let published = published.borrow();
    let shown = published.last().unwrap().playback.as_ref().unwrap();
    assert_eq!(title(&shown.metadata), "Title track-1");
    assert_eq!(shown.position.unwrap().position_ms, 30_000);
}

#[gpui::test]
fn artwork_comes_from_the_image_store(cx: &mut TestAppContext) {
    let fixture = LiveCase::new(cx);
    let art = BridgeImageRef {
        id: "release-1".into(),
        version: "1".into(),
        image_type: BridgeLibraryImageType::Cover,
    };
    fixture.images.answer_picture(
        BridgeCoverImageSource::Library { image: art.clone() },
        512,
        BridgePictureFit::Contain,
        Ok(crate::pictures::png()),
    );
    let published = Rc::new(RefCell::new(Vec::new()));
    let (_events, receive) = async_channel::unbounded();
    let first = fixture.connect(cx, published.clone(), receive.clone());
    fixture.read.owe(Ok(covered_track(art)));
    fixture.settle(cx);
    let picture = published.borrow().last().unwrap().artwork.clone().unwrap();
    cx.update(|cx| first.update(cx, |first, cx| first.close(cx)));
    let _second = fixture.connect(cx, published.clone(), receive);
    fixture.settle(cx);
    let reused = published.borrow().last().unwrap().artwork.clone().unwrap();
    assert!(Arc::ptr_eq(&reused, &picture));
    assert_eq!(fixture.line.call_count("fetch_library_image_bytes"), 1,);
}

/// The system's media controls show the track with no picture. No media session error happened,
/// so none is reported.
#[gpui::test]
fn a_cover_that_cannot_be_read_is_no_media_session_error(cx: &mut TestAppContext) {
    let fixture = LiveCase::new(cx);
    let art = BridgeImageRef {
        id: "release-1".into(),
        version: "1".into(),
        image_type: BridgeLibraryImageType::Cover,
    };
    fixture.images.answer_picture(
        BridgeCoverImageSource::Library { image: art.clone() },
        512,
        BridgePictureFit::Contain,
        Err(BridgeError::internal("The cover could not be read")),
    );
    let published = Rc::new(RefCell::new(Vec::new()));
    let (_events, receive) = async_channel::unbounded();
    let _session = fixture.connect(cx, published.clone(), receive);
    fixture.read.owe(Ok(covered_track(art)));
    fixture.settle(cx);

    let published = published.borrow();
    let last = published.last().unwrap();
    assert!(last.playback.is_some());
    assert!(last.artwork.is_none());
}

#[gpui::test]
fn a_replaced_cover_and_an_old_seek_cannot_reach_a_new_preview(cx: &mut TestAppContext) {
    let fixture = LiveCase::new(cx);
    let art = BridgeImageRef {
        id: "release-1".into(),
        version: "1".into(),
        image_type: BridgeLibraryImageType::Cover,
    };
    fixture.images.answer_picture(
        BridgeCoverImageSource::Library { image: art.clone() },
        512,
        BridgePictureFit::Contain,
        Ok(crate::pictures::png()),
    );
    let published = Rc::new(RefCell::new(Vec::new()));
    let (events, receive) = async_channel::unbounded();
    let session = fixture.connect(cx, published.clone(), receive);
    fixture.settle(cx);
    fixture.line.hold("fetch_library_image_bytes");
    fixture.read.owe(Ok(covered_track(art)));
    fixture.settling.wait(cx, |_| fixture.unanswered.value()).unwrap();
    assert_eq!(fixture.store.unanswered_images(), 1);
    let old = published.borrow().last().unwrap().playback.as_ref().unwrap().occurrence;

    fixture.timeline.owe(Ok(preview_line(false)));
    fixture.read.owe(Ok(preview(true)));
    fixture.settling.wait(cx, |_| fixture.unanswered.value()).unwrap();
    assert_eq!(fixture.store.unanswered_images(), 0);
    let before = published.borrow().len();
    fixture.clock.set(START + 200);
    events
        .try_send(MediaEvent::Transport {
            occurrence: old,
            command: MediaCommand::SeekToMicros(40_000_000),
            valid: Box::new(|| true),
        })
        .ok()
        .unwrap();
    fixture.line.release("fetch_library_image_bytes");
    fixture.settle(cx);
    let written = published.borrow();
    assert_eq!(written.len(), before);
    assert!(written.last().unwrap().artwork.is_none());
    assert_eq!(
        written.last().unwrap().playback.as_ref().unwrap().position.unwrap().position_ms,
        45_000
    );
    assert!(!fixture.line.calls().iter().any(|call| call.name.ends_with("seek_by_ratio")));
    drop(written);

    cx.update(|cx| session.update(cx, |session, cx| session.close(cx)));
    assert!(published.borrow().last().unwrap().playback.is_none());
}
