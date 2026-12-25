use std::rc::Rc;

use bae_gpui_bae_kit::text;
use bae_gpui_bae_kit_views::{
    GpuiMenuInPlace, GpuiMenuItem, MenuAccessory, MenuEntry, MenuKind, MenuSubmenu,
};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, AnyElement, App, AppContext, IntoElement, ParentElement, Styled};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 13] = [
    component("gpui.component.menu.open", |_, cx| {
        let entries = vec![item("Off"), checked("Only me"), item("Everyone")];
        menu(entries, Some(1), cx)
    }),
    component("gpui.component.menu-item.plain", |_, cx| menu(vec![item("Only me")], None, cx)),
    component("gpui.component.menu-item.with-keys", |_, cx| {
        let keyed = GpuiMenuItem::new("Only me", |_, _| {}).shortcut(Some("Ctrl+I".into()));
        menu(vec![MenuEntry::Item(keyed)], None, cx)
    }),
    component("gpui.component.menu-item.checked", |_, cx| menu(vec![checked("Only me")], None, cx)),
    component("gpui.component.menu-item.highlighted", |_, cx| {
        menu(vec![item("Only me")], Some(0), cx)
    }),
    component("gpui.component.menu-item.off", |_, cx| {
        let off = GpuiMenuItem::new("Only me", |_, _| {}).enabled(false);
        menu(vec![MenuEntry::Item(off)], None, cx)
    }),
    component("gpui.component.menu-item.heading", |_, cx| {
        menu(vec![MenuEntry::Heading("Folders".into()), item("Music")], None, cx)
    }),
    component("gpui.component.menu-item.divider", |_, cx| {
        menu(vec![item("Refresh"), MenuEntry::Divider, item("Remove folder")], None, cx)
    }),
    component("gpui.component.menu-item.submenu", |_, cx| {
        menu(vec![submenu("Music", None)], None, cx)
    }),
    component("gpui.component.menu-item.submenu-with-a-problem", |_, cx| {
        let help = "bae reached the system’s limit on watched folders at Downloads/Albums/2024.";
        let problem = MenuAccessory::Problem(Some(help.into()));
        menu(vec![submenu("Downloads", Some(problem))], None, cx)
    }),
    component("gpui.component.menu-item.submenu-highlighted", |_, cx| {
        menu(vec![submenu("Downloads", Some(MenuAccessory::Problem(None)))], Some(0), cx)
    }),
    component("gpui.component.menu-item.submenu-scanning", |_, cx| {
        let strings = BaeShotLook::COMPONENT.strings();
        let words = text!(strings, Core, "ui.import.scan.activity").into_owned().into();
        let scanning = MenuAccessory::Scanning { words, help: None };
        menu(vec![submenu("Music", Some(scanning))], None, cx)
    }),
    component("gpui.component.menu-item.submenu-on-the-network", |_, cx| {
        let help = "bae checks this folder for changes every 5 minutes.";
        let network = MenuAccessory::Network(Some(help.into()));
        menu(vec![submenu("Shared Music", Some(network))], None, cx)
    }),
];

pub(super) fn item(title: &'static str) -> MenuEntry {
    MenuEntry::Item(GpuiMenuItem::new(title, |_, _| {}))
}

pub(super) fn checked(title: &'static str) -> MenuEntry {
    MenuEntry::Item(GpuiMenuItem::new(title, |_, _| {}).checked(true))
}

fn submenu(title: &'static str, accessory: Option<MenuAccessory>) -> MenuEntry {
    MenuEntry::Submenu(MenuSubmenu {
        id: title.into(),
        title: title.into(),
        entries: Rc::from([]),
        accessory,
    })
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

fn menu(entries: Vec<MenuEntry>, highlighted: Option<usize>, cx: &mut App) -> AnyElement {
    let face = face(entries, highlighted, MenuKind::Menu, cx);
    preview(div().flex().child(face)).into_any_element()
}
