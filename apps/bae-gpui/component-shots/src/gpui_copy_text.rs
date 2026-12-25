use bae_gpui_bae_kit::{
    strings::{LocalePreferences, MessageBugs, Strings},
    theme::ThemeSpace,
};
use bae_gpui_bae_kit_views::shot_elements::shown_text;
use bae_gpui_components::{BoxRow, GpuiBox, GpuiServedAddresses, ServedAddress};
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use gpui::{
    div, point, px, AnyElement, AnyWindowHandle, App, AppContext, HeadlessAppContext, IntoElement,
    ParentElement, Styled, Window,
};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const HOVERED: Scene<ComponentDraw> =
    component("gpui.component.copy-text.hovered", |window, cx| draw(false, window, cx));

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.copy-text.one-address", |window, cx| draw(false, window, cx)),
    HOVERED,
    component("gpui.component.copy-text.several-addresses", |window, cx| draw(true, window, cx)),
];

pub(super) fn settle_hovered(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
) -> gpui::Result<()> {
    component_settle(cx, window)?;
    cx.update_window(window, |_, window, cx| {
        let y = window.viewport_size().height / 2. + ThemeSpace::RELATED;
        window.simulate_mouse_move(point(px(160.), y), cx);
    })
}

fn draw(several: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = BaeShotLook::COMPONENT.theme();
    let strings = Strings::new(
        LocalePreferences { languages: vec!["en".into()], ..Default::default() }.resolve(),
        MessageBugs::new(|message| panic!("{message}")),
    );
    let strings = cx.new(|_| strings);
    let address = |url: &'static str, network: &'static str| ServedAddress {
        url: url.into(),
        network: Some(network.into()),
    };
    let mut addresses = vec![address("http://192.168.1.20:4533", "Wi-Fi")];
    if several {
        addresses.push(address("http://100.64.0.3:4533", "Tailscale"));
    }
    let details = GpuiServedAddresses(addresses).element(theme, &strings, window, cx);
    let row = div()
        .flex()
        .flex_col()
        .gap(ThemeSpace::INLINE)
        .child(shown_text("Available on", cx))
        .child(details);
    preview(GpuiBox { rows: vec![BoxRow::Content(row.into_any_element())], empty: None }.element(
        theme,
        &BaeShotLook::COMPONENT.strings(),
        window,
        cx,
    ))
}
