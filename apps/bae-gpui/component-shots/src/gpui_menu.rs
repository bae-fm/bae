use bae_gpui_bae_kit_views::{GpuiMenuInPlace, GpuiMenuItem, MenuEntry, MenuKind};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, AnyElement, App, AppContext, IntoElement, ParentElement, Styled};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.menu.open", |_, cx| {
        let entries = vec![item("Off"), checked("Only me"), item("Everyone")];
        menu(entries, Some(1), cx)
    })];

pub(super) fn item(title: &'static str) -> MenuEntry {
    MenuEntry::Item(GpuiMenuItem::new(title, |_, _| {}))
}

pub(super) fn checked(title: &'static str) -> MenuEntry {
    MenuEntry::Item(GpuiMenuItem::new(title, |_, _| {}).checked(true))
}

/// A menu's face as wide as its longest line.
pub(super) fn face(
    entries: Vec<MenuEntry>,
    highlighted: Option<usize>,
    kind: MenuKind,
    cx: &mut App,
) -> GpuiMenuInPlace {
    let look = BaeShotLook::COMPONENT;
    let strings = cx.new(|_| look.strings());
    GpuiMenuInPlace { entries, highlighted, kind, theme: look.theme(), strings }
}

pub(super) fn menu(
    entries: Vec<MenuEntry>,
    highlighted: Option<usize>,
    cx: &mut App,
) -> AnyElement {
    let face = face(entries, highlighted, MenuKind::Menu, cx);
    preview(div().flex().child(face)).into_any_element()
}
