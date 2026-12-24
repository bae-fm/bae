use std::collections::HashMap;

use bae_gpui_bae_kit::{theme::GpuiWindowTheme, BridgeOtherName};
use bae_gpui_library_browse::GpuiOtherNames;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, AppContext, ParentElement, Styled, Window};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.other-names.none-yet", |w, cx| draw(&[], "", w, cx)),
    component("gpui.component.other-names.two-names", |w, cx| {
        draw(&["M. Quill", "Mara Q."], "", w, cx)
    }),
    component("gpui.component.other-names.typed", |w, cx| {
        draw(&["M. Quill", "Mara Q."], "Mara Quill", w, cx)
    }),
];

fn draw(
    names: &'static [&'static str],
    typed: &'static str,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let shown = window.use_keyed_state("other-names", cx, |window, cx| {
        let look = BaeShotLook::COMPONENT;
        let theme = GpuiWindowTheme::fixed(look.theme(), cx);
        let strings = cx.new(|_| look.strings());
        let mut list = GpuiOtherNames::new(typed.into(), theme, strings, window, cx);
        let names: Vec<_> = names
            .iter()
            .map(|&name| BridgeOtherName { key: name.into(), name: name.into() })
            .collect();
        list.follow(&names, &HashMap::new(), window, cx);
        list
    });
    preview(div().w(px(480.)).child(shown))
}
