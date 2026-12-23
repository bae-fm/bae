use bae_gpui_bae_kit::theme::GpuiThemeColor;
use bae_gpui_components::GpuiLightboxCaption;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, ParentElement, Styled};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.lightbox-caption.name", |_, cx| {
        let theme = BaeShotLook::COMPONENT.theme();
        let caption = GpuiLightboxCaption::element("front.jpg".into(), theme, cx);
        preview(div().w_full().bg(theme.color(GpuiThemeColor::BACKDROP)).child(caption))
    })];
