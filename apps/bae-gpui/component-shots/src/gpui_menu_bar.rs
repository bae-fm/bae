use std::rc::Rc;

use bae_gpui::GpuiMenuBar;
use bae_gpui_bae_kit::text_direction::TextDirection;
use bae_gpui_bae_kit_views::AnchorBounds;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, AnyElement, IntoElement, ParentElement, Styled};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.menu-bar.closed", |_, _| bar(None)),
    component("gpui.component.menu-bar.a-menu-open", |_, _| bar(Some(1))),
];

/// The bar with the menu at `open` open.
fn bar(open: Option<usize>) -> AnyElement {
    preview(div().w_full().child(element(open))).into_any_element()
}

/// The bar with the menu at `open` open, with no menu under it.
pub(super) fn element(open: Option<usize>) -> GpuiMenuBar {
    let titles = ["bae", "File", "Edit", "View", "Playback", "Window", "Help"];
    GpuiMenuBar {
        titles: titles.map(Into::into).into(),
        open,
        anchors: titles.map(|_| AnchorBounds::default()).into(),
        press: Rc::new(|_, _, _| {}),
        direction: TextDirection::LeftToRight,
        theme: BaeShotLook::COMPONENT.theme(),
    }
}
