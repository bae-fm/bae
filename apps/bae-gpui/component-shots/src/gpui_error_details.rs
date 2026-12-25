use bae_gpui_bae_kit::text_direction::TextDirection;
use bae_gpui_bae_kit_views::GpuiErrorDetails;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, IntoElement, ParentElement, Styled};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.error-details.causes", |_, cx| {
        let theme = BaeShotLook::COMPONENT.theme();
        let details = GpuiErrorDetails::new(
            "The sign-in settings file is missing.\nOAuthConfig: missing client id".into(),
            None,
            "Copy details".into(),
            cx.focus_handle(),
            TextDirection::LeftToRight,
        );
        preview(div().w_full().child(details.element(theme, true, cx))).into_any_element()
    })];
