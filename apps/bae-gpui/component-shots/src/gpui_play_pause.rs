use bae_gpui_now_playing::GpuiPlayPause;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App, Window};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.play-pause.paused", |window, cx| {
        play_pause(false, false, window, cx)
    }),
    component("gpui.component.play-pause.playing", |window, cx| {
        play_pause(true, false, window, cx)
    }),
    component("gpui.component.play-pause.waiting", |window, cx| {
        play_pause(false, true, window, cx)
    }),
];

fn play_pause(
    is_playing: bool,
    waits_on_storage: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let focus =
        window.use_keyed_state("play-pause-focus", cx, |_, cx| cx.focus_handle()).read(cx).clone();
    preview(
        GpuiPlayPause { focus: &focus, is_playing, waits_on_storage, theme: look.theme() }.element(
            &look.strings(),
            |_, _, _| {},
            cx,
        ),
    )
}
