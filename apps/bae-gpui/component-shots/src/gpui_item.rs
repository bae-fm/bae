use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiThemeColor, GpuiThemeIcon, ThemeSpace},
    BridgeDownloadKind, BridgeStorageInspectorFile,
};
use bae_gpui_bae_kit_views::{control::symbol, shot_elements::shown_text, GpuiItem};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, AnyElement, App, IntoElement, ParentElement, Rgba, Styled};

use crate::{
    gpui_failed_transfer_row as failed_transfer_row, gpui_file_row as file_row,
    scenes::{component, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 8] = [
    component("gpui.component.item.icon-text-trailing", |_, cx| {
        preview(
            failed(cx).element(BaeShotLook::COMPONENT.theme(), TextDirection::LeftToRight).w_full(),
        )
    }),
    component("gpui.component.item.empty-lead-keeps-the-edge", |_, cx| {
        let theme = BaeShotLook::COMPONENT.theme();
        let mut warning = GpuiItem::new(shown_text("Dropbox signed this device out.", cx));
        warning.lead = Some(glyph("error.svg", theme.color(GpuiThemeColor::WARNING)));
        let mut file = GpuiItem::new(shown_text("01 Example Track.flac", cx));
        file.trail = Some(shown_text("34.1 MB", cx));
        preview(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(ThemeSpace::GROUP)
                .child(warning.element(theme, TextDirection::LeftToRight))
                .child(file.element(theme, TextDirection::LeftToRight)),
        )
    }),
    component("gpui.component.item.two-lines", |_, cx| {
        let theme = BaeShotLook::COMPONENT.theme();
        let content = div().child(shown_text("3 uploading", cx)).child(
            div()
                .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                .child(shown_text("96 MB of 221 MB", cx)),
        );
        let mut item = GpuiItem::new(content.into_any_element());
        item.lead = Some(glyph("info.svg", theme.accent()));
        preview(item.element(theme, TextDirection::LeftToRight).w_full())
    }),
    component("gpui.component.item.among-rows-with-a-notice", |window, cx| {
        let first = file_row::row(named("01 Harbor Lights.flac", 34_100_000), window, cx);
        let failed = failed_transfer_row::row(
            failed_transfer_row::download(BridgeDownloadKind::Pin),
            window,
            cx,
        );
        let second = file_row::row(named("02 The Long Way Home.flac", 38_900_000), window, cx);
        preview(div().w_full().child(first).child(failed).child(second))
    }),
    component("gpui.component.item.center-lead", |_, cx| {
        variant(cx, |item| item.center_lead = true)
    }),
    component("gpui.component.item.center-trail", |_, cx| {
        variant(cx, |item| item.center_trail = true)
    }),
    component("gpui.component.item.start-lead", |_, cx| variant(cx, |item| item.start_lead = true)),
    component("gpui.component.item.wide", |_, cx| variant(cx, |item| item.wide = true)),
];

/// A file at rest, as the file row's shots show it.
fn named(name: &str, size: u64) -> BridgeStorageInspectorFile {
    BridgeStorageInspectorFile {
        original_filename: name.into(),
        file_size: size,
        ..file_row::file(None, None, None)
    }
}

fn failed(cx: &App) -> GpuiItem {
    let mut item = GpuiItem::new(shown_text("Download failed", cx));
    item.lead =
        Some(glyph("error.svg", BaeShotLook::COMPONENT.theme().color(GpuiThemeColor::DANGER)));
    item.trail = Some(shown_text("2m ago", cx));
    item
}

fn variant(cx: &App, change: impl FnOnce(&mut GpuiItem)) -> AnyElement {
    let mut item = failed(cx);
    change(&mut item);
    let row = item.element(BaeShotLook::COMPONENT.theme(), TextDirection::LeftToRight);
    preview(row.w_full())
}

fn glyph(path: &'static str, color: Rgba) -> AnyElement {
    symbol(path, GpuiThemeIcon::MEDIUM.circle_symbol_size(), color).into_any_element()
}
