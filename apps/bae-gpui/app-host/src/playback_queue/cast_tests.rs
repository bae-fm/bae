use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeBrowsingFor, BridgeCastReceiver, BridgeCastTranscodeFormat, BridgeError,
    BridgeRendererKind,
};
use bae_gpui_bae_kit_services::{Cast, CastStore};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::{FakeCast, OwedAnswers, RecordedCall};
use bae_gpui_test_support::Settling;
use gpui::{AppContext, TestAppContext};

async fn written(
    cx: &TestAppContext,
    write: impl FnOnce(Arc<FakeCast>) -> gpui::Task<Result<(), BridgeError>>,
) -> Vec<RecordedCall> {
    let line = OwedAnswers::default();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let cast = Arc::new(FakeCast { line: line.clone(), write: Some(Ok(())), ..Default::default() });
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
    let store = cx.new(|_| CastStore::new(UnansweredCount::default()));
    let receiver = BridgeCastReceiver {
        id: "desk".into(),
        name: "Desk".into(),
        kind: BridgeRendererKind::AirPlay,
        model: None,
        address: "192.0.2.1".into(),
        takes_volume: true,
    };
    store.update(cx, |store, cx| {
        store.start(receiver, |id, prompt| cast.cast_to(id, prompt), cx);
    });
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
