use bae_gpui_bae_kit::{BridgeLookupChoiceEdit, BridgeLookupFailure};
use bae_gpui_release_editing::{
    ChipContent, ChipTrailing, ChipWait, GpuiIdentifierChip, GpuiIdentifierChipView,
    IdentifierChipStyle, IdentifierChipValues, TitleSearch, TitleSearchChip,
};
use bae_gpui_shots_harness::Scene;
use gpui::{div, AnyElement, App, IntoElement, ParentElement, Styled, Window};

use crate::{
    gpui_identifier_band::{actions, band_window, popover_under},
    scenes::{component, preview, ComponentDraw},
};

const BARCODE: &str = "0 41234 56789 2";

pub(super) const SCENES: [Scene<ComponentDraw>; 11] = [
    component("gpui.component.identifier-chip.off", |window, cx| {
        show(toggle(IdentifierChipStyle::Off, ChipTrailing::Nothing), window, cx)
    }),
    component("gpui.component.identifier-chip.on", |window, cx| {
        show(toggle(IdentifierChipStyle::On, ChipTrailing::Nothing), window, cx)
    }),
    component("gpui.component.identifier-chip.found", |window, cx| {
        show(toggle(IdentifierChipStyle::Found, ChipTrailing::Nothing), window, cx)
    }),
    component("gpui.component.identifier-chip.searching", |window, cx| {
        let trailing = ChipTrailing::Wait(ChipWait::Searching);
        show(toggle(IdentifierChipStyle::On, trailing), window, cx)
    }),
    component("gpui.component.identifier-chip.reading", |window, cx| {
        let mut chip =
            GpuiIdentifierChip::dash("chip".into(), "Disc ID".into(), ChipContent::Empty);
        chip.style = IdentifierChipStyle::On;
        chip.trailing = ChipTrailing::Wait(ChipWait::Reading);
        show(chip, window, cx)
    }),
    component("gpui.component.identifier-chip.waiting", |window, cx| title(true, window, cx)),
    component("gpui.component.identifier-chip.failed", |window, cx| {
        let trailing = ChipTrailing::Failed { failure: BridgeLookupFailure::Timeout };
        show(toggle(IdentifierChipStyle::On, trailing), window, cx)
    }),
    component("gpui.component.identifier-chip.dash", |window, cx| {
        let chip = GpuiIdentifierChip::dash("chip".into(), "Barcode".into(), ChipContent::Empty);
        show(chip, window, cx)
    }),
    component("gpui.component.identifier-chip.title-search", |window, cx| title(false, window, cx)),
    component("gpui.component.identifier-chip.several-values", |window, cx| {
        show(several(), window, cx)
    }),
    component("gpui.component.identifier-chip.several-values-shown", |window, cx| {
        let chip = element(several(), window, cx);
        // Under the middle of the chip's +2 button.
        popover_under(chip, values().all, 166.5, window, cx)
    }),
];

fn toggle(style: IdentifierChipStyle, trailing: ChipTrailing) -> GpuiIdentifierChip {
    GpuiIdentifierChip {
        id: "chip".into(),
        label: "Barcode".into(),
        content: ChipContent::Value(BARCODE.into()),
        style,
        trailing,
        help: None,
        press: Some(BridgeLookupChoiceEdit::SetBarcodeExcluded {
            code: BARCODE.into(),
            excluded: true,
        }),
        enabled: true,
    }
}

fn values() -> IdentifierChipValues {
    let all = [BARCODE, "0 41234 56789 3", "0 41234 56789 4"].map(String::from);
    IdentifierChipValues { shown: BARCODE.into(), more_count: 2, all: all.to_vec() }
}

fn several() -> GpuiIdentifierChip {
    GpuiIdentifierChip {
        id: "chip".into(),
        label: "Barcode".into(),
        content: ChipContent::Values(values()),
        style: IdentifierChipStyle::On,
        trailing: ChipTrailing::Nothing,
        help: None,
        press: None,
        enabled: true,
    }
}

fn element(chip: GpuiIdentifierChip, window: &mut Window, cx: &mut App) -> AnyElement {
    let parts = band_window(window, cx);
    let view = window.use_keyed_state("identifier-chip", cx, |_, cx| {
        GpuiIdentifierChipView::new(chip, actions(), parts, cx)
    });
    view.into_any_element()
}

fn show(chip: GpuiIdentifierChip, window: &mut Window, cx: &mut App) -> AnyElement {
    let chip = element(chip, window, cx);
    preview(div().flex().child(chip))
}

fn title(waiting: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let parts = band_window(window, cx);
    let chip = window.use_keyed_state("identifier-title", cx, |window, cx| {
        let search = TitleSearch {
            album: "Low Tide Hours".into(),
            artist: "Mara Quill".into(),
            style: IdentifierChipStyle::On,
            waiting,
            trailing: match waiting {
                true => ChipTrailing::Wait(ChipWait::Waiting),
                false => ChipTrailing::Nothing,
            },
        };
        TitleSearchChip::new(search, actions(), parts.theme, parts.strings, window, cx)
    });
    preview(div().flex().child(chip))
}
