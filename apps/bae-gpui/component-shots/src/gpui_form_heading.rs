use bae_gpui_release_editing::GpuiFormHeading;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, IntoElement, ParentElement, Styled};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.form-heading.heading", |_, _| {
        let heading =
            GpuiFormHeading { title: "Release".into(), theme: BaeShotLook::COMPONENT.theme() };
        preview(div().w(px(480.)).child(heading)).into_any_element()
    })];
