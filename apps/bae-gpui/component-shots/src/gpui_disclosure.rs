use bae_gpui_bae_kit::{
    strings::{LocalePreferences, MessageBugs, Strings},
    text_direction::TextDirection,
    theme::ThemeSpace,
};
use bae_gpui_bae_kit_views::control::Control;
use bae_gpui_components::GpuiDisclosure;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, AnyElement, App, IntoElement, ParentElement, Styled, Window};

use crate::scenes::{component, preview, preview_slot, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.disclosure.closed", |window, cx| draw(false, window, cx)),
    component("gpui.component.disclosure.open", |window, cx| draw(true, window, cx)),
];

fn draw(expanded: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let strings = Strings::new(
        LocalePreferences { languages: vec!["en".into()], ..Default::default() }.resolve(),
        MessageBugs::new(|message| panic!("{message}")),
    );
    let disclosure = GpuiDisclosure {
        control: Control::new("advanced", "Advanced", &cx.focus_handle()),
        group_focus: cx.focus_handle(),
        label: "Advanced".into_any_element(),
        expanded,
        direction: TextDirection::LeftToRight,
        theme: BaeShotLook::COMPONENT.theme(),
    };
    let slot = || div().py(ThemeSpace::RELATED).child(preview_slot("", cx)).into_any_element();
    let slots = if expanded { vec![slot(), slot()] } else { Vec::new() };
    preview(disclosure.element(&strings, || slots, |_, _, _| {}, window, cx))
}
