use std::rc::Rc;

use bae_gpui_bae_kit::{
    playback_line::{PlaybackLine, PlaybackSubject},
    theme::GpuiWindowTheme,
    BridgeTrackBuffered, BridgeTrackBufferedChange, BridgeTrackSpan,
};
use bae_gpui_bae_kit_store::LatestStream;
use bae_gpui_components::{GpuiSeekBar, SeekBarKind};
use bae_gpui_fake_core::{FakeStream, OwedAnswers, SettleStep};
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use gpui::{
    div, AnyElement, AnyWindowHandle, App, AppContext, Global, HeadlessAppContext, ParentElement,
    Styled, Window,
};

use crate::scenes::{component, preview, ComponentDraw};

/// The track that the board's bar plays, 5:03 long and 1:42 in.
const TRACK: &str = "track";

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.seek-bar.playing", |window, cx| bar(Some(&[(0., 0.6)]), window, cx)),
    component("gpui.component.seek-bar.holes", |window, cx| {
        bar(Some(&[(0., 0.3), (0.55, 0.7)]), window, cx)
    }),
    component("gpui.component.seek-bar.off", |window, cx| bar(None, window, cx)),
];

/// The queue that the held parts' stream answers from.
struct Parts(OwedAnswers);

impl Global for Parts {}

/// Hand the bar its held parts, then settle as any component.
pub(super) fn settle(cx: &mut HeadlessAppContext, window: AnyWindowHandle) -> gpui::Result<()> {
    cx.run_until_parked();
    let line = cx.update(|cx| cx.global::<Parts>().0.clone());
    while line.settle_step(false, 0).map_err(std::io::Error::other)? == SettleStep::Delivered {
        cx.run_until_parked();
    }
    component_settle(cx, window)
}

/// The playing track's bar with the parts in `held` on this computer, or with nothing playing.
fn bar(held: Option<&'static [(f64, f64)]>, window: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let shown = window.use_keyed_state("seek-bar", cx, |_, cx| {
        let theme = GpuiWindowTheme::fixed(look.theme(), cx);
        let strings = cx.new(|_| look.strings());
        let line = OwedAnswers::default();
        cx.set_global(Parts(line.clone()));
        let source = FakeStream::new(&line, "feed_track_buffered");
        let (stream, feed) = LatestStream::<BridgeTrackBuffered>::track_buffered(
            source.clone(),
            |error, _| panic!("the buffered feed failed ({error})"),
            cx,
        );
        let bar = cx.new(|cx| {
            let kind = SeekBarKind::PlayingTrack { on_show_remaining_time: Box::new(|_, _| {}) };
            GpuiSeekBar::new(
                kind,
                strings,
                theme,
                Rc::new(|| 0),
                Rc::new(|bug| panic!("{bug}")),
                |_, _| {},
                cx,
            )
        });
        if let Some(held) = held {
            let ranges = held.iter().map(|&(start, end)| BridgeTrackSpan { start, end }).collect();
            source.owe(Ok(vec![BridgeTrackBufferedChange {
                key: TRACK.into(),
                value: Some(BridgeTrackBuffered { ranges }),
            }]));
            let line = PlaybackLine {
                subject: PlaybackSubject::Track(TRACK.into()),
                position_ms: 102_000,
                duration_ms: Some(303_000),
                moving: false,
                at_ms: 0,
                seeks: 0,
            };
            bar.update(cx, |bar, cx| {
                bar.hold(Some(stream.source(TRACK)), cx);
                bar.show(Some(line), cx);
            });
        }
        (bar, feed)
    });
    let bar = shown.read(cx).0.clone();
    preview(div().w_full().child(bar))
}
