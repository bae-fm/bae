use std::time::{Duration, SystemTime};

use bae_gpui_bae_kit::{
    theme::GpuiWindowTheme, BridgeCountdown, BridgeSideHeading, BridgeSidePausePrompt,
};
use bae_gpui_bae_kit_views::GpuiSidePause;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, AppContext, ParentElement, Styled, Window};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.side-pause.counting-down", |w, cx| {
        draw(side(), Some("side"), true, w, cx)
    }),
    component("gpui.component.side-pause.paused", |w, cx| draw(side(), None, true, w, cx)),
    component("gpui.component.side-pause.box-cleared", |w, cx| draw(side(), None, false, w, cx)),
    component("gpui.component.side-pause.disc", |w, cx| {
        draw(BridgeSideHeading::Disc { disc: 2 }, Some("disc"), true, w, cx)
    }),
];

fn side() -> BridgeSideHeading {
    BridgeSideHeading::Sided { side_letter: "A".into() }
}

/// `counting` names the medium whose next part a countdown of 12 seconds starts.
fn draw(
    ended: BridgeSideHeading,
    counting: Option<&'static str>,
    keep_pausing: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let card = window.use_keyed_state("side-pause-card", cx, |_, cx| {
        let look = BaeShotLook::COMPONENT;
        let now = SystemTime::UNIX_EPOCH;
        let prompt = BridgeSidePausePrompt {
            id: "pause".into(),
            ended,
            countdown: counting.map(|medium| BridgeCountdown {
                key: format!("core.playback.pause.{medium}_ended.countdown"),
                until: now + Duration::from_secs(12),
            }),
        };
        let strings = cx.new(|_| look.strings());
        let theme = GpuiWindowTheme::fixed(look.theme(), cx);
        cx.new(|cx| {
            let mut card = GpuiSidePause::new(
                prompt,
                strings,
                theme,
                now,
                |_, _, _| (),
                |bug| panic!("{bug}"),
                cx,
            );
            card.set_keep_pausing(keep_pausing, cx);
            card
        })
    });
    preview(div().relative().w_full().h(px(340.)).child(card.read(cx).clone()))
}
