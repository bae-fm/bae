use bae_gpui_bae_kit::{
    strings::{LocalePreferences, MessageBugs, Strings},
    theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::{shot_elements::shot_text, Pasteboard};
use bae_gpui_components::{BoxRow, GpuiBox, GpuiCopyText};
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use gpui::{
    div, point, px, AnyElement, AnyWindowHandle, App, HeadlessAppContext, IntoElement,
    ParentElement, Styled, Window,
};

use crate::scenes::{component, preview, ComponentDraw};

const ADDRESS: &str = "http://192.168.1.20:4533";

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
    let copy = |id: &'static str, text: &'static str, after: Option<&'static str>| {
        GpuiCopyText {
            id: id.into(),
            text: text.into(),
            after: after.map(Into::into),
            focus: cx.focus_handle(),
        }
        .element(theme, &strings, Pasteboard::copy, cx)
    };
    let details = GpuiThemeTextStyle::DETAIL
        .styled_div(true)
        .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
        .flex();
    let details = if several {
        let address_line = |address| {
            div()
                .flex()
                .items_baseline()
                .gap(ThemeSpace::INLINE)
                .child(div().w(ThemeSpace::EDGE - ThemeSpace::INLINE).text_right().child("•"))
                .child(address)
        };
        details.flex_col().child(shot_text("Apps connect at:", cx)).child(
            div()
                .mt(ThemeSpace::LINE)
                .child(address_line(copy("wifi-copy", ADDRESS, Some("(Wi-Fi)"))))
                .child(address_line(copy(
                    "vpn-copy",
                    "http://100.64.0.3:4533",
                    Some("(Tailscale)"),
                ))),
        )
    } else {
        details.items_baseline().child(shot_text("Apps connect at ", cx)).child(copy(
            "wifi-copy",
            ADDRESS,
            None,
        ))
    };
    let row = div()
        .flex()
        .flex_col()
        .gap(ThemeSpace::INLINE)
        .child(shot_text("Available on", cx))
        .child(details);
    preview(GpuiBox { rows: vec![BoxRow::Content(row.into_any_element())], empty: None }.element(
        theme,
        &BaeShotLook::COMPONENT.strings(),
        window,
        cx,
    ))
}
