use std::rc::Rc;

use bae_gpui_bae_kit::theme::GpuiThemeColor;
use bae_gpui_components::GpuiDiscogsDataNotice;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, ParentElement, Pixels, Styled};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.discogs-data-notice.one-line", |_, _| draw(px(300.), false)),
    component("gpui.component.discogs-data-notice.wrapped", |_, _| draw(px(100.), false)),
    component("gpui.component.discogs-data-notice.on-the-dark-ground", |_, _| draw(px(300.), true)),
];

fn draw(width: Pixels, on_stage: bool) -> AnyElement {
    let theme = BaeShotLook::COMPONENT.theme();
    let notice = GpuiDiscogsDataNotice {
        id: "discogs-data-notice".into(),
        page: Some(url::Url::parse("https://www.discogs.com/release/1").expect("a fixed address")),
        on_stage,
        theme,
        open: Rc::new(|_, _, _| {}),
    };
    let ground = div().w(width).child(notice);
    let ground = match on_stage {
        true => ground.bg(theme.color(GpuiThemeColor::BACKDROP)),
        false => ground,
    };
    preview(ground)
}
