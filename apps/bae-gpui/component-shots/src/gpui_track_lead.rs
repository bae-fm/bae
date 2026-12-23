use std::rc::Rc;

use bae_gpui_album_tracks::{GpuiTrackLead, TrackLeadActions};
use bae_gpui_bae_kit::BridgeCurrentTrackState;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{px, AnyElement, App};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.track-lead.number", |_, cx| draw(None, false, cx)),
    component("gpui.component.track-lead.hover", |_, cx| draw(None, true, cx)),
    component("gpui.component.track-lead.current", |_, cx| {
        draw(Some(BridgeCurrentTrackState::Playing), false, cx)
    }),
    component("gpui.component.track-lead.pause", |_, cx| {
        draw(Some(BridgeCurrentTrackState::Playing), true, cx)
    }),
];

fn draw(current: Option<BridgeCurrentTrackState>, hover: bool, cx: &App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let actions = TrackLeadActions {
        focus: cx.focus_handle(),
        on_play: Rc::new(|_, _| ()),
        on_pause: Rc::new(|_, _| ()),
        on_resume: Rc::new(|_, _| ()),
    };
    let lead = GpuiTrackLead { number: "4".into(), current, hover, width: px(22.) };
    preview(lead.element(actions, look.theme(), &look.strings(), cx))
}
