//! The bar's volume controls: mute and the slider, or for a receiver that takes no volume from
//! bae, a line saying where the volume is set.

use bae_gpui_app_host::now_playing_window::{BarSetup, BarWindow};
use bae_gpui_bae_kit::{BridgeCastReceiver, BridgeRemotePlayback, BridgeRendererKind};
use bae_gpui_bae_kit_services::CastStore;
use gpui::TestAppContext;

fn receiver(takes_volume: bool) -> BridgeRemotePlayback {
    BridgeRemotePlayback::On {
        device: BridgeCastReceiver {
            id: "den".into(),
            name: "Den".into(),
            kind: BridgeRendererKind::Dlna,
            model: None,
            address: "192.168.1.57".into(),
            takes_volume,
        },
    }
}

#[gpui::test]
fn store_names_the_receiver_without_volume(cx: &mut TestAppContext) {
    cx.update(|cx| {
        let store = CastStore::new(cx);
        assert_eq!(store.receiver_without_volume(cx), None);
        store.apply_status(receiver(true), cx);
        assert_eq!(store.receiver_without_volume(cx), None);
        store.apply_status(receiver(false), cx);
        assert_eq!(store.receiver_without_volume(cx), Some("Den"));
        store.apply_status(BridgeRemotePlayback::Local, cx);
        assert_eq!(store.receiver_without_volume(cx), None);
    });
}

/// The bar once playback is on `remote`.
async fn bar_on(remote: BridgeRemotePlayback) -> BarWindow {
    let stage = BarWindow::open(BarSetup::default()).await;
    let cast = stage.cast.clone();
    stage.window.app.cx.update(|cx| cast.apply_status(remote, cx));
    stage.window.app.settle().expect("the window settles");
    stage
}

#[gpui::test]
async fn line_in_place_of_mute(_cx: &mut TestAppContext) {
    let mut stage = bar_on(receiver(false)).await;
    let shown = stage.shown();
    assert!(shown.words.iter().any(|words| words == "Volume is set on Den"), "{shown:?}");
    assert!(!shown.has("Mute") && !shown.has("Volume"), "{shown:?}");
    stage.finish();
}

#[gpui::test]
async fn mute_and_slider_kept(_cx: &mut TestAppContext) {
    let mut stage = bar_on(receiver(true)).await;
    let shown = stage.shown();
    assert!(!shown.words.iter().any(|words| words.starts_with("Volume is set on")), "{shown:?}");
    assert!(shown.has("Mute") && shown.has("Volume"), "{shown:?}");
    stage.finish();
}
