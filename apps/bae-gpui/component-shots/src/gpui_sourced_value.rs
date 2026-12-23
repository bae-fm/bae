use bae_gpui_bae_kit::{
    bridge_words::StatedValue,
    theme::{GpuiThemeColor, GpuiThemeTextStyle},
};
use bae_gpui_release_editing::GpuiSourcedValue;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App, ParentElement, Styled};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.sourced-value.one-record", |_, cx| draw(&[("1992", "")], cx)),
    component("gpui.component.sourced-value.records-differ", |_, cx| {
        draw(&[("1992", "MusicBrainz"), ("1993", "Discogs")], cx)
    }),
];

/// The value in the type of a pressing row's year.
fn draw(values: &[(&str, &str)], cx: &App) -> AnyElement {
    let strong = GpuiThemeTextStyle::STRONG;
    let line = strong.styled_div(true).font(strong.tabular_font());
    let look = BaeShotLook::COMPONENT;
    let values: Vec<StatedValue> = values
        .iter()
        .map(|&(value, catalogs)| StatedValue { value: value.into(), catalogs: catalogs.into() })
        .collect();
    let value = GpuiSourcedValue::new(&values, &look.strings()).element(look.theme(), cx);
    preview(line.text_color(look.theme().color(GpuiThemeColor::TEXT_PRIMARY)).child(value))
}
