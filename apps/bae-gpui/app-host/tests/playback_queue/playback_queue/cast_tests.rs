use bae_gpui_bae_kit::{
    BridgeCastReceiver, BridgeListedCastReceiver, BridgePlaybackValueState, BridgePlaybackValues,
    BridgeRemotePlayback, BridgeRendererKind,
};
use bae_gpui_bae_kit_services::{fixed_value, PlaybackSources};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::OwedAnswers;
use bae_gpui_test_support::Settling;
use gpui::TestAppContext;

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
