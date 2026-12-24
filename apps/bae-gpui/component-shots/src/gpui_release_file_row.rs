use std::rc::Rc;

use bae_gpui_bae_kit::bridge_words::{BridgeText, ShownFileSize};
use bae_gpui_release_editing::{GpuiReleaseFileRow, ReleaseFileAction, SourceAudition};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, IntoElement, ParentElement, SharedString, Styled, Window};

use crate::{
    gpui_presentations::strings,
    scenes::{component, preview, ComponentDraw},
};

#[derive(Clone, Copy)]
enum Action {
    Open,
    Play,
    Nothing,
}

pub(super) const SCENES: [Scene<ComponentDraw>; 5] = [
    component("gpui.component.release-file-row.opens", |window, cx| {
        row("rip.log", 4_000, None, Action::Open, window, cx)
    }),
    component("gpui.component.release-file-row.audio", |window, cx| {
        row("01 Northbound.flac", 33_000_000, None, Action::Play, window, cx)
    }),
    component("gpui.component.release-file-row.other", |window, cx| {
        row(".DS_Store", 6_000, None, Action::Nothing, window, cx)
    }),
    component("gpui.component.release-file-row.damaged", |window, cx| {
        let damage = Some("No audio bae can read");
        row("01 Northbound.flac", 33_000_000, damage, Action::Nothing, window, cx)
    }),
    component("gpui.component.release-file-row.long-name", |window, cx| {
        let name = "Mara Quill - Low Tide Hours - 1992 - EAC rip log with the drive offset and \
                    every read.log";
        row(name, 4_000, None, Action::Open, window, cx)
    }),
];

fn row(
    name: &'static str,
    size: u64,
    damage: Option<&'static str>,
    action: Action,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let strings = strings(window, cx);
    let size = ShownFileSize::new(size).text(strings.read(cx));
    let action = match action {
        Action::Open => Some(ReleaseFileAction::Open(Rc::new(|_, _| {}))),
        Action::Play => Some(ReleaseFileAction::Audition(SourceAudition {
            playing: false,
            perform: Rc::new(|_, _| {}),
        })),
        Action::Nothing => None,
    };
    let row = GpuiReleaseFileRow {
        id: SharedString::from(name).into(),
        name: name.into(),
        size: size.into(),
        damage: damage.map(SharedString::from),
        action,
        strings,
        theme: BaeShotLook::COMPONENT.theme(),
        enabled: true,
    };
    preview(div().w(px(480.)).child(row)).into_any_element()
}
