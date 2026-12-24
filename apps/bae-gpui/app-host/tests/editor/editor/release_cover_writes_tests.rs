//! The order in which a release's picked covers reach core.

use bae_gpui_bae_kit::BridgeCoverSelection;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_release_editing::ReleaseCoverWrites;
use gpui::TestAppContext;

use crate::FakeApp;

fn picture(id: &str) -> BridgeCoverSelection {
    BridgeCoverSelection::ReleaseImage { file_id: id.into() }
}

#[gpui::test]
async fn cover_picks_keep_their_order(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let line = app.host.line.clone();
    let writes = {
        let line = line.clone();
        app.cx.update(|cx| {
            ReleaseCoverWrites::new(
                move |release, selection| {
                    let line = line.clone();
                    let arguments = format!("{release}, {selection:?}");
                    Box::pin(async move { line.call("change_cover", &arguments, || Ok(())).await })
                },
                cx,
            )
        })
    };
    let asked = |line: &bae_gpui_fake_core::OwedAnswers| -> Vec<String> {
        let calls = line.calls().into_iter().filter(|call| call.name == "change_cover");
        calls.map(|call| call.arguments).collect()
    };

    line.hold("change_cover");
    let saves: Vec<_> = ["first", "second", "third"]
        .map(|id| writes.change_cover("release".into(), picture(id)))
        .into_iter()
        .map(|save| app.cx.update(|cx| cx.spawn(async move |_| save.await)))
        .collect();
    app.settle().unwrap();
    // The later picks wait for the first.
    assert_eq!(asked(&line), [format!("release, {:?}", picture("first"))]);

    line.release("change_cover");
    app.settle().unwrap();
    for save in saves {
        save.await.expect("the fake saves each cover");
    }
    let expected: Vec<String> =
        ["first", "second", "third"].map(|id| format!("release, {:?}", picture(id))).into();
    assert_eq!(asked(&line), expected);
    app.finish();
}
