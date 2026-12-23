use std::rc::Rc;

use bae_gpui_album_page::GpuiReleasePicker;
use bae_gpui_bae_kit::{BridgeAlbumReleaseChoices, BridgeReleaseChoice, BridgeReleaseName};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App, AppContext, Window};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.release-picker.two-releases", |w, cx| {
        draw(&["CD", "LP"], 0, None, w, cx)
    }),
    component("gpui.component.release-picker.three-releases", |w, cx| {
        draw(&["CD", "LP", "Remaster"], 1, None, w, cx)
    }),
    component("gpui.component.release-picker.playing", |w, cx| {
        draw(&["CD", "LP"], 0, Some("LP"), w, cx)
    }),
];

fn draw(
    releases: &[&str],
    selected: u32,
    playing: Option<&str>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let choices = BridgeAlbumReleaseChoices {
        releases: releases
            .iter()
            .map(|&name| BridgeReleaseChoice {
                id: name.into(),
                name: BridgeReleaseName::Named { name: name.into() },
                holds_current_track: playing == Some(name),
            })
            .collect(),
        shown_release_index: selected,
        shown_release_can_become_primary: false,
        shows_release_choices: true,
    };
    let strings = cx.new(|_| BaeShotLook::COMPONENT.strings());
    preview(GpuiReleasePicker { choices: &choices, select: Rc::new(|_, _, _| {}) }.element(
        BaeShotLook::COMPONENT.theme(),
        &strings,
        window,
        cx,
    ))
}
