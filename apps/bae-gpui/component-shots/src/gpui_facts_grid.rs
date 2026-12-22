use bae_gpui_bae_kit::text_direction::TextDirection;
use bae_gpui_components::{GpuiFact, GpuiFactsGrid};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App, Styled};

use crate::scenes::{component, preview, ComponentDraw};

const FOLDER: (&str, &str) = ("Folder", "Library/Imported files");
const LONG_FOLDER: (&str, &str) =
    ("Folder", "Library/Imported files/External drive backup/Original disc images/Disc 2");
const KIND: (&str, &str) = ("Kind", "Audio");
const FORMAT: (&str, &str) = ("Format", "FLAC 16/44.1");
const SIZE: (&str, &str) = ("Size", "34.1 MB");

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.facts-grid.file-facts", |_, cx| {
        draw(&[FOLDER, KIND, FORMAT, SIZE], false, cx)
    }),
    component("gpui.component.facts-grid.some-facts", |_, cx| draw(&[KIND, SIZE], false, cx)),
    component("gpui.component.facts-grid.long-value", |_, cx| {
        draw(&[LONG_FOLDER, KIND, FORMAT, SIZE], false, cx)
    }),
    component("gpui.component.facts-grid.wide", |_, cx| {
        draw(&[FOLDER, KIND, FORMAT, SIZE], true, cx)
    }),
];

fn draw(facts: &[(&'static str, &'static str)], wide: bool, cx: &App) -> AnyElement {
    let facts = facts
        .iter()
        .map(|&(label, value)| GpuiFact {
            id: label.into(),
            label: label.into(),
            value: value.into(),
            numeric: label == SIZE.0,
        })
        .collect();
    preview(
        GpuiFactsGrid { facts, wide }
            .element(BaeShotLook::COMPONENT.theme(), TextDirection::LeftToRight, cx)
            .w_full(),
    )
}
