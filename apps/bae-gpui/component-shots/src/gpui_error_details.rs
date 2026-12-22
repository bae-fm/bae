use bae_gpui_bae_kit_views::GpuiErrorDetails;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, IntoElement, ParentElement, Styled};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.error-details.causes", |_, cx| {
        let theme = BaeShotLook::COMPONENT.theme();
        let details = GpuiErrorDetails {
            causes: "The sign-in settings file is missing.\nOAuthConfig: missing client id".into(),
            excerpt: None,
            copy_label: "Copy details".into(),
            copy_focus: cx.focus_handle(),
        };
        preview(div().w_full().child(details.element(theme, true, cx))).into_any_element()
    })];
