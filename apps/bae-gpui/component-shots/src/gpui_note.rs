use bae_gpui_bae_kit::theme::ThemeSpace;
use bae_gpui_components::GpuiNote;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, ParentElement, Styled};

use crate::scenes::{component, preview, ComponentDraw};

#[expect(
    clippy::disallowed_methods,
    reason = "the preview places its parts from the left, as its board does"
)]
pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.note.default", |_, cx| {
        preview(
            div().pl(ThemeSpace::EDGE).child(
                GpuiNote("A shared folder is required to invite people to the library.".into())
                    .element(BaeShotLook::COMPONENT.theme(), cx),
            ),
        )
    })];
