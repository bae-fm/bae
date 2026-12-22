use bae_gpui_bae_kit::{
    BridgeMediaControlPlayback, BridgePlayOutcome, BridgePlaybackTimeline,
    BridgePlaybackValueState, BridgePlaybackValues, BridgePreviewState, BridgePreviewTarget,
    BridgeQueueEntry, BridgeQueueStatus, BridgeRemotePlayback, BridgeRepeatMode,
};
use bae_gpui_bae_kit_services::{
    fixed_value, PlaybackCommands, PlaybackMirrors, PlaybackSources, PreviewCommand,
};
use bae_gpui_bae_kit_store::{PulledValues, ScreenSubscription, UnansweredCount};
use bae_gpui_fake_core::{
    fake_current_track, fake_queue_entry, FakePlayback, OwedAnswers, PullQueue, RecordedCall,
};
use bae_gpui_test_support::Settling;
use gpui::TestAppContext;
use std::sync::Arc;

pub(super) struct Fixture {
    line: OwedAnswers,
    settling: Settling,
    unanswered: UnansweredCount,
    pub(super) queue: Arc<PullQueue<Vec<BridgeQueueEntry>>>,
    preview: Arc<PullQueue<BridgePreviewState>>,
    target: BridgePreviewTarget,
    playback: BridgePlaybackValueState,
    pub(super) mirrors: PlaybackMirrors,
    _reads: [ScreenSubscription; 8],
}

impl Fixture {
    pub(super) fn open(cx: &TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let settling = cx.update(|cx| Settling::install(cx, line.clone()));
        let unanswered = UnansweredCount::default();
        let queue = PullQueue::new(&line, "subscribe_up_next");
        let preview = PullQueue::new(&line, "subscribe_preview");
        let target = BridgePreviewTarget {
            path: b"/preview.wav".to_vec(),
            name: "preview.wav".into(),
            start_sample: 96_000,
            end_sample: Some(192_000),
        };
        queue.owe(Ok(vec![fake_queue_entry("entry-a"), fake_queue_entry("entry-b")]));
        preview.owe(Ok(BridgePreviewState::Playing { target: target.clone(), duration_ms: 2_000 }));
        let playback = BridgePlaybackValueState::Playing { track: fake_current_track("track-a") };
        let (mirrors, _reads) = cx.update(|cx| {
            PlaybackSources {
                values: fixed_value(BridgePlaybackValues {
                    state: playback.clone(),
                    volume: 0.5,
                    is_muted: false,
                    remote: BridgeRemotePlayback::Local,
                    failure: None,
                }),
                queue_status: fixed_value(BridgeQueueStatus {
                    context: None,
                    shuffled: false,
                    repeat_mode: BridgeRepeatMode::Off,
                    has_next: true,
                    has_previous: false,
                    up_next_count: 2,
                    is_empty: false,
                }),
                up_next: PulledValues::map(queue.clone(), std::convert::identity),
                preview: PulledValues::map(preview.clone(), std::convert::identity),
                media_control: fixed_value(BridgeMediaControlPlayback::Preview {
                    target: target.clone(),
                    duration_ms: 2_000,
                    is_playing: true,
                }),
                timeline: fixed_value(BridgePlaybackTimeline { library: None, preview: None }),
                receivers: fixed_value(Vec::new()),
                picker_empty: fixed_value(true),
            }
            .follow(
                &unanswered,
                |operation, error| panic!("{operation} failed ({error})"),
                cx,
            )
        });
        let fixture =
            Self { line, settling, unanswered, queue, preview, target, playback, mirrors, _reads };
        fixture.settle(cx);
        fixture
    }

    pub(super) fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.unanswered.value()).unwrap();
    }
}

#[gpui::test]
fn pause_and_scrub_a_preview_over_the_live_queue(cx: &mut TestAppContext) {
    let fixture = Fixture::open(cx);
    let player =
        FakePlayback::new(fixture.line.clone(), Ok(()), Ok(BridgePlayOutcome::Playing), Ok(()));
    player.preview(PreviewCommand::SetPaused(true)).unwrap();
    player.preview(PreviewCommand::SeekByRatio(0.5)).unwrap();
    fixture
        .preview
        .owe(Ok(BridgePreviewState::Paused { target: fixture.target.clone(), duration_ms: 2_000 }));
    fixture.settle(cx);

    assert_eq!(
        fixture
            .line
            .calls()
            .into_iter()
            .filter(|call| call.name == "preview" || call.name == "transport")
            .collect::<Vec<_>>(),
        [
            RecordedCall::new("preview", "SetPaused(true)"),
            RecordedCall::new("preview", "SeekByRatio(0.5)"),
        ],
    );
    cx.update(|cx| {
        let mirrors = &fixture.mirrors;
        let values = mirrors.values.read(cx).as_ref().unwrap().as_ref().unwrap();
        assert_eq!(values.state, fixture.playback);
        let queue = mirrors.up_next.read(cx).as_ref().unwrap().as_ref().unwrap();
        assert_eq!(
            queue.iter().map(|entry| entry.entry_id.as_str()).collect::<Vec<_>>(),
            ["entry-a", "entry-b"]
        );
        assert!(matches!(mirrors.preview.read(cx), Some(Ok(BridgePreviewState::Paused { .. }))));
    });
}
