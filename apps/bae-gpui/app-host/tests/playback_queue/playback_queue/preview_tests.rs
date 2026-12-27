use bae_gpui_bae_kit::{
    BridgeMediaControlPlayback, BridgePlaybackValueState, BridgePlaybackValues, BridgePreviewState,
    BridgePreviewTarget, BridgeRemotePlayback,
};
use bae_gpui_bae_kit_services::{fixed_value, PlaybackSources, PreviewAudio};
use bae_gpui_bae_kit_store::{PulledValues, UnansweredCount};
use bae_gpui_fake_core::{
    fake_current_track, fake_queue_entry, fake_up_next, FakePreviewAudio, OwedAnswers, PullQueue,
    RecordedCall,
};
use bae_gpui_test_support::Settling;
use gpui::TestAppContext;

use crate::followed_stores::{follow_playback, no_failure, stopped_sources};

#[gpui::test]
fn pause_and_scrub_a_preview_over_the_live_queue(cx: &mut TestAppContext) {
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
    queue.owe(Ok(fake_up_next(vec![fake_queue_entry("entry-a"), fake_queue_entry("entry-b")])));
    preview.owe(Ok(BridgePreviewState::Playing { target: target.clone(), duration_ms: 2_000 }));
    let playback = BridgePlaybackValueState::Playing { track: fake_current_track("track-a") };
    let sources = PlaybackSources {
        values: fixed_value(BridgePlaybackValues {
            state: playback.clone(),
            volume: 0.5,
            is_muted: false,
            remote: BridgeRemotePlayback::Local,
            failure: None,
        }),
        up_next: PulledValues::map(queue, std::convert::identity),
        preview: PulledValues::map(preview.clone(), std::convert::identity),
        media_control: fixed_value(BridgeMediaControlPlayback::Preview {
            target: target.clone(),
            duration_ms: 2_000,
            is_playing: true,
        }),
        ..stopped_sources()
    };
    let followed = cx.update(|cx| follow_playback(sources, &line, &unanswered, no_failure, cx));
    settling.wait(cx, |_| unanswered.value()).unwrap();

    let preview_audio = FakePreviewAudio { line: line.clone(), ..Default::default() };
    preview_audio.preview_set_paused(true);
    preview_audio.preview_seek_by_ratio(0.5);
    preview.owe(Ok(BridgePreviewState::Paused { target, duration_ms: 2_000 }));
    settling.wait(cx, |_| unanswered.value()).unwrap();

    assert_eq!(
        line.calls()
            .into_iter()
            .filter(|call| call.name.starts_with("preview_"))
            .collect::<Vec<_>>(),
        [
            RecordedCall::new("preview_set_paused", "true"),
            RecordedCall::new("preview_seek_by_ratio", "0.5"),
        ],
    );
    cx.update(|cx| {
        let store = followed.stores.playback.read(cx);
        assert_eq!(store.now_playing().read(cx), &playback);
        assert_eq!(
            store
                .manual_queue()
                .read(cx)
                .entries
                .iter()
                .map(|entry| entry.entry_id.as_str())
                .collect::<Vec<_>>(),
            ["entry-a", "entry-b"]
        );
        assert!(matches!(store.preview().read(cx), BridgePreviewState::Paused { .. }));
    });
}
