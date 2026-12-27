use std::rc::Rc;

use bae_gpui_bae_kit::theme::GpuiThemeColor;
use bae_gpui_components::{CaptionDiscogsDataNotice, GpuiDiscogsDataNotice, GpuiLightboxCaption};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, AnyElement, App, ParentElement, Styled};
use url::Url;

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.lightbox-caption.name", |_, cx| draw(None, cx)),
    component("gpui.component.lightbox-caption.name-and-discogs-notice", |_, cx| {
        let notice = GpuiDiscogsDataNotice {
            id: "lightbox-discogs-data-notice".into(),
            page: Url::parse("https://www.discogs.com/release/1").expect("an address"),
            on_stage: true,
            theme: BaeShotLook::COMPONENT.theme(),
            open: Rc::new(|_, _, _| {}),
        };
        let focus = cx.focus_handle();
        draw(Some(CaptionDiscogsDataNotice { notice: Some(notice), focus }), cx)
    }),
];

fn draw(discogs: Option<CaptionDiscogsDataNotice>, cx: &App) -> AnyElement {
    let theme = BaeShotLook::COMPONENT.theme();
    let caption = GpuiLightboxCaption::element("front.jpg".into(), discogs, theme, cx);
    preview(div().w_full().bg(theme.color(GpuiThemeColor::BACKDROP)).child(caption))
}
