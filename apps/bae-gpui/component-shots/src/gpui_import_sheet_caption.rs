use std::rc::Rc;

use bae_gpui_bae_kit::{
    BridgeMappingContainer, BridgeMediumSide, BridgeSheetBound, BridgeSheetGroup, BridgeSheetLines,
    BridgeSheetReferenceOptions, BridgeSheetSideChoice, BridgeTrackSide,
};
use bae_gpui_release_editing::{GpuiImportSheetCaption, SheetCaptionActions};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, IntoElement, ParentElement, Pixels, Styled, Window};

use crate::{
    gpui_presentations::{stack, strings},
    scenes::{component, preview, ComponentDraw},
};

/// The release table's narrowest width.
const NARROW: Pixels = px(552.);
const WIDE: Pixels = px(1200.);
const LONG_SHEET: &str = "A long descriptor filename that must remain inside Source.cue";
const LONG_AUDIO: &str = "A very long source filename that must remain inside its column.flac";

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.import-sheet-caption.default", |window, cx| {
        let bound = caption(
            sheet(1, "Field Recordings CD1.cue", Some("Field Recordings CD1.flac")),
            window,
            cx,
        );
        let unbound = caption(sheet(2, "Field Recordings CD2.cue", None), window, cx);
        preview(div().flex().flex_col().w_full().child(bound).child(unbound)).into_any_element()
    }),
    component("gpui.component.import-sheet-caption.long-name-bound", |window, cx| {
        sized(NARROW, Some(LONG_AUDIO), window, cx)
    }),
    component("gpui.component.import-sheet-caption.long-name-unbound", |window, cx| {
        sized(NARROW, None, window, cx)
    }),
    component("gpui.component.import-sheet-caption.long-name-bound-1200-points", |window, cx| {
        sized(WIDE, Some(LONG_AUDIO), window, cx)
    }),
];

fn sized(
    width: Pixels,
    audio: Option<&'static str>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let caption = caption(sheet(1, LONG_SHEET, audio), window, cx);
    preview(div().w(width).child(caption)).into_any_element()
}

fn caption(sheet: BridgeSheetGroup, window: &mut Window, cx: &mut App) -> GpuiImportSheetCaption {
    let look = BaeShotLook::COMPONENT;
    let stack = stack(window, cx);
    let strings = strings(window, cx);
    GpuiImportSheetCaption {
        sheet,
        actions: SheetCaptionActions {
            open: Rc::new(|_, _, _, _| {}),
            place: Rc::new(|_, _, _, _| {}),
            bind: Rc::new(|_, _, _, _, _| {}),
        },
        stack,
        strings,
        theme: look.theme(),
        enabled: true,
    }
}

/// A sheet on disc `disc` whose one FILE line plays `audio`, or none.
pub(super) fn sheet(disc: u32, name: &str, audio: Option<&str>) -> BridgeSheetGroup {
    let line = BridgeSheetReferenceOptions {
        file_reference: "disc.wav".into(),
        bound: audio
            .map(|audio| BridgeMappingContainer { file_id: audio.into(), name: audio.into() }),
        options: Vec::new(),
    };
    let (bound, bound_audio, unbound_references) = match line.bound.clone() {
        Some(container) => (
            BridgeSheetBound::Describes { container },
            BridgeSheetLines::One { reference: line },
            BridgeSheetLines::None,
        ),
        None => (
            BridgeSheetBound::Unresolved { requested: vec![line.file_reference.clone()] },
            BridgeSheetLines::None,
            BridgeSheetLines::One { reference: line },
        ),
    };
    let choice = BridgeSheetSideChoice {
        side: BridgeMediumSide { medium: disc, side: 1 },
        heading: BridgeTrackSide::Disc { disc },
    };
    BridgeSheetGroup {
        sheet_id: name.into(),
        name: name.into(),
        bound,
        bound_audio,
        unbound_references,
        assigned: Some(choice.clone()),
        side_choices: vec![choice],
    }
}
