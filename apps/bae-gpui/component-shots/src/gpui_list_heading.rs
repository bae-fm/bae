use std::rc::Rc;

use bae_gpui_bae_kit::text_direction::TextDirection;
use bae_gpui_library_browse::{GpuiListHeading, ListHeadingSeeAll};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, ParentElement, Styled};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.list-heading.default", |_, cx| draw(None, false, cx)),
    component("gpui.component.list-heading.count", |_, cx| draw(Some("8"), false, cx)),
    component("gpui.component.list-heading.see-all", |_, cx| draw(Some("8"), true, cx)),
    component("gpui.component.list-heading.some-not-in-the-library", |_, cx| {
        draw(Some("8, 1 in your library"), false, cx)
    }),
];

fn draw(count: Option<&'static str>, see_all: bool, cx: &mut App) -> AnyElement {
    let see_all = see_all.then(|| ListHeadingSeeAll {
        id: "see-all".into(),
        label: "See all".into(),
        open: Rc::new(|_, _| {}),
    });
    let heading = GpuiListHeading {
        title: "Works".into(),
        count: count.map(Into::into),
        see_all,
        direction: TextDirection::LeftToRight,
    };
    let width = if count.is_some() { px(480.) } else { px(60.) };
    preview(div().w(width).child(heading.element(BaeShotLook::theme(), cx)))
}
