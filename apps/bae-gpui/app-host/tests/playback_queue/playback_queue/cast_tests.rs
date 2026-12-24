use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeBrowsingFor, BridgeCastReceiver, BridgeCastTranscodeFormat, BridgeError,
    BridgeListedCastReceiver, BridgePlaybackValueState, BridgePlaybackValues, BridgeRemotePlayback,
    BridgeRendererKind,
};
use bae_gpui_bae_kit_services::{fixed_value, Cast, CastStart, PlaybackSources};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::{FakeCast, FakeCastSettingWrites, OwedAnswers, RecordedCall};
use bae_gpui_test_support::Settling;
use gpui::{AppContext, TestAppContext};

use crate::followed_stores::{follow_playback, no_failure, stopped_sources, Followed};

fn receiver(takes_volume: bool) -> BridgeCastReceiver {
    BridgeCastReceiver {
        id: "desk".into(),
        name: "Desk".into(),
        kind: BridgeRendererKind::AirPlay,
        model: None,
        address: "192.0.2.1".into(),
        takes_volume,
    }
}

fn follow(sources: PlaybackSources, cx: &TestAppContext) -> Followed {
    let line = OwedAnswers::default();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let unanswered = UnansweredCount::default();
    let followed = cx.update(|cx| follow_playback(sources, &line, &unanswered, no_failure, cx));
    settling.wait(cx, |_| unanswered.value()).unwrap();
    followed
}

fn casting_to(device: BridgeCastReceiver) -> PlaybackSources {
    PlaybackSources {
        values: fixed_value(BridgePlaybackValues {
            state: BridgePlaybackValueState::Stopped,
            volume: 1.,
            is_muted: false,
            remote: BridgeRemotePlayback::On { device },
            failure: None,
        }),
        ..stopped_sources()
    }
}

async fn written(
    cx: &TestAppContext,
    write: impl FnOnce(Arc<FakeCast>) -> gpui::Task<Result<(), BridgeError>>,
) -> Vec<RecordedCall> {
    let line = OwedAnswers::default();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let setting_writes = Some(FakeCastSettingWrites::Answer(Ok(())));
    let cast = Arc::new(FakeCast { line: line.clone(), setting_writes, ..Default::default() });
    let answer = write(cast);
    settling.wait(cx, |_| 0).unwrap();
    answer.await.unwrap();
    line.calls()
}

#[test]
fn start_discovery_names_the_asker() {
    let cast = FakeCast::default();
    cast.start_discovery(BridgeBrowsingFor::Picker);
    assert_eq!(cast.line.calls(), [RecordedCall::new("start_discovery", "Picker")]);
}

#[test]
fn stop_discovery_names_the_asker() {
    let cast = FakeCast::default();
    cast.stop_discovery(BridgeBrowsingFor::SettingsPage);
    assert_eq!(cast.line.calls(), [RecordedCall::new("stop_discovery", "SettingsPage")]);
}

#[gpui::test]
fn cast_to_names_the_receiver(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let cast =
        Arc::new(FakeCast { line: line.clone(), outcome: Some(Ok(())), ..Default::default() });
    let start =
        cx.new(|_| CastStart::new(cast, UnansweredCount::default(), |error, _| panic!("{error}")));
    start.update(cx, |start, cx| start.cast(receiver(true), cx));
    settling.wait(cx, |_| 0).unwrap();
    assert_eq!(
        line.calls(),
        [RecordedCall::new("cast_to", "desk"), RecordedCall::new("cast_answer", "desk")]
    );
}

#[test]
fn stop_casting_is_recorded() {
    let cast = FakeCast::default();
    cast.stop_casting();
    assert_eq!(cast.line.calls(), [RecordedCall::new("stop_casting", "")]);
}

#[gpui::test]
async fn set_enabled_writes_the_switch(cx: &mut TestAppContext) {
    let executor = cx.executor();
    let calls = written(cx, |cast| executor.spawn(cast.set_enabled(false))).await;
    assert_eq!(calls, [RecordedCall::new("set_enabled", "false")]);
}

#[gpui::test]
async fn set_transcode_format_writes_the_format(cx: &mut TestAppContext) {
    let executor = cx.executor();
    let calls = written(cx, |cast| {
        executor.spawn(cast.set_transcode_format(BridgeCastTranscodeFormat::Mp3))
    })
    .await;
    assert_eq!(calls, [RecordedCall::new("set_transcode_format", "Mp3")]);
}

#[gpui::test]
fn the_device_that_plays_is_the_casting_device(cx: &mut TestAppContext) {
    let followed = follow(casting_to(receiver(true)), cx);
    cx.update(|cx| {
        assert_eq!(followed.stores.cast.casting_device(cx), Some(&receiver(true)));
        assert_eq!(followed.stores.cast.casting_device_name(cx), Some("Desk"));
        assert_eq!(followed.stores.cast.receiver_without_volume(cx), None);
    });
}

#[gpui::test]
fn a_receiver_with_no_volume_is_named(cx: &mut TestAppContext) {
    let followed = follow(casting_to(receiver(false)), cx);
    cx.update(|cx| assert_eq!(followed.stores.cast.receiver_without_volume(cx), Some("Desk")));
}

#[gpui::test]
fn a_list_with_no_receivers_lists_nothing(cx: &mut TestAppContext) {
    let followed = follow(stopped_sources(), cx);
    cx.update(|cx| {
        assert!(followed.stores.cast.receivers().read(cx).is_empty());
        assert!(*followed.stores.cast.lists_nothing().read(cx));
        assert_eq!(followed.stores.cast.casting_device(cx), None);
    });
}

#[gpui::test]
fn the_receivers_read_fills_the_list(cx: &mut TestAppContext) {
    let listed = BridgeListedCastReceiver { receiver: receiver(true), is_casting: false };
    let sources = PlaybackSources {
        receivers: fixed_value(vec![listed.clone()]),
        picker_empty: fixed_value(false),
        ..stopped_sources()
    };
    let followed = follow(sources, cx);
    cx.update(|cx| {
        assert_eq!(followed.stores.cast.receivers().read(cx), &[listed]);
        assert!(!*followed.stores.cast.lists_nothing().read(cx));
    });
}
