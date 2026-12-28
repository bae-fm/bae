use std::rc::Rc;

use bae_gpui_album_tracks::GpuiTrackCreditsFace;
use bae_gpui_bae_kit_views::{GpuiPopover, PopoverArrow};
use bae_gpui_fixtures::album::details::track_credits;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, IntoElement, ParentElement, Styled, Window};

use crate::scenes::{component, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.track-credits.work-musicians-and-production", |window, cx| {
        under_control(true, window, cx)
    }),
    component("gpui.component.track-credits.no-work", |window, cx| {
        under_control(false, window, cx)
    }),
];

fn under_control(work: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let face = GpuiTrackCreditsFace {
        credits: &track_credits(work),
        open_link: Rc::new(|_, _, _| {}),
        open_work: Rc::new(|_, _, _| {}),
        theme: BaeShotLook::theme(),
    };
    let popover = GpuiPopover {
        theme: BaeShotLook::theme(),
        width: px(420.),
        flush: false,
        arrow: PopoverArrow::FromRight { above_control: false, distance: px(40.) },
        content: face.element(&BaeShotLook::strings(), window, cx),
    };
    div()
        .relative()
        .w_full()
        .h(px(520.))
        .bg(BaeShotLook::theme().surfaces().elevated)
        .child(div().absolute().top(px(10.)).right_0().child(popover))
        .into_any_element()
}
