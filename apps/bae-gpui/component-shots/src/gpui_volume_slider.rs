use std::sync::Arc;

use bae_gpui_bae_kit::{
    theme::GpuiWindowTheme, BridgeCastReceiver, BridgeQueueStatus, BridgeRemotePlayback,
    BridgeRendererKind, BridgeRepeatMode, BridgeTrackBufferedChange,
};
use bae_gpui_bae_kit_services::{CastStore, PlaybackStore};
use bae_gpui_bae_kit_store::{LatestStream, UnansweredCount};
use bae_gpui_fake_core::{FakePlayback, FakeStream, OwedAnswers};
use bae_gpui_now_playing::GpuiVolumeSlider;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App, AppContext, Window};

use crate::scenes::{component, preview, ComponentDraw};

/// What playback is on: a volume and mute, or a receiver that takes no volume from bae.
enum Shown {
    Level(f32, bool),
    Receiver(&'static str),
}

pub(super) const SCENES: [Scene<ComponentDraw>; 6] = [
    component("gpui.component.volume-slider.resting", |window, cx| {
        slider(Shown::Level(0.7, false), window, cx)
    }),
    component("gpui.component.volume-slider.silent", |window, cx| {
        slider(Shown::Level(0., false), window, cx)
    }),
    component("gpui.component.volume-slider.low", |window, cx| {
        slider(Shown::Level(0.55, false), window, cx)
    }),
    component("gpui.component.volume-slider.muted", |window, cx| {
        slider(Shown::Level(0.7, true), window, cx)
    }),
    component("gpui.component.volume-slider.full", |window, cx| {
        slider(Shown::Level(1., false), window, cx)
    }),
    component("gpui.component.volume-slider.no-volume", |window, cx| {
        slider(Shown::Receiver("Living Room"), window, cx)
    }),
];

fn slider(shown: Shown, window: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let slider = window.use_keyed_state("volume-slider", cx, |_, cx| {
        let theme = GpuiWindowTheme::fixed(look.theme(), cx);
        let strings = cx.new(|_| look.strings());
        let store = store(cx);
        let cast = CastStore::new(cx);
        match shown {
            Shown::Level(volume, muted) => store.update(cx, |store, cx| {
                store.apply_level(volume, muted, cx);
                store.apply_queue_status(
                    BridgeQueueStatus {
                        context: None,
                        shuffled: false,
                        repeat_mode: BridgeRepeatMode::Off,
                        has_next: false,
                        has_previous: false,
                        up_next_count: 0,
                        is_empty: true,
                    },
                    cx,
                );
            }),
            Shown::Receiver(name) => cast.apply_status(
                BridgeRemotePlayback::On {
                    device: BridgeCastReceiver {
                        id: name.into(),
                        name: name.into(),
                        kind: BridgeRendererKind::Dlna,
                        model: None,
                        address: "192.0.2.1".into(),
                        takes_volume: false,
                    },
                },
                cx,
            ),
        }
        cx.new(|cx| {
            GpuiVolumeSlider::new(
                &store,
                cast,
                Arc::new(FakePlayback::default()),
                UnansweredCount::default(),
                |error, _| panic!("the volume write failed ({error})"),
                strings,
                theme,
                cx,
            )
        })
    });
    preview(slider.read(cx).clone())
}

/// A playback store that no read writes into.
fn store(cx: &mut App) -> gpui::Entity<PlaybackStore> {
    let source = FakeStream::<BridgeTrackBufferedChange>::new(
        &OwedAnswers::default(),
        "feed_track_buffered",
    );
    let (track_buffered, _feed) = LatestStream::track_buffered(
        source,
        |error, _| panic!("the buffered feed failed ({error})"),
        cx,
    );
    cx.new(|cx| {
        PlaybackStore::new(
            track_buffered,
            UnansweredCount::default(),
            |error| panic!("the upcoming list could not close its read ({error})"),
            cx,
        )
    })
}
