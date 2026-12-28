use std::rc::Rc;

use bae_gpui_bae_kit::{
    theme::{GpuiWindowTheme, ThemeSpace},
    BridgeArtworkImageNumber, BridgeBarcodeStep, BridgeCatalogCandidate, BridgeCatalogStep,
    BridgeChipLook, BridgeChipState, BridgeChipTrailing, BridgeDiscIdRow, BridgeDiscIdStep,
    BridgeIdentifyRun, BridgeIsrcStep, BridgeLookupState, BridgeSearchStep, BridgeSignalValueRow,
};
use bae_gpui_bae_kit_views::{GpuiPopover, PopoverArrow};
use bae_gpui_release_editing::{
    GpuiIdentifierBand, GpuiIdentifierValuesPopover, IdentifierBandActions, IdentifierBandWindow,
    IDENTIFIER_VALUES_WIDTH,
};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{
    div, px, AnyElement, App, AppContext, IntoElement, ParentElement, Pixels, Styled, Window,
};

use crate::{
    gpui_presentations::stack,
    scenes::{component, preview, ComponentDraw},
};

/// How high a chip is, which a popover under one stands below.
const CHIP_HEIGHT: Pixels = px(19.);
/// How far the board's popover has its arrow from its right edge.
const ARROW_FROM_RIGHT: Pixels = px(75.);

pub(super) const SCENES: [Scene<ComponentDraw>; 12] = [
    component("gpui.component.identifier-band.found", |window, cx| {
        show(identified(BridgeChipLook::Found), None, window, cx)
    }),
    component("gpui.component.identifier-band.nothing-found", |window, cx| {
        show(identified(BridgeChipLook::On), None, window, cx)
    }),
    component("gpui.component.identifier-band.wrapped", |window, cx| {
        show(identified(BridgeChipLook::Found), Some(px(300.)), window, cx)
    }),
    component("gpui.component.identifier-band.left-out", |window, cx| {
        let mut run = identified(BridgeChipLook::Off);
        run.catalog = BridgeCatalogStep::Numbers {
            rows: vec![value_row("HR-1042", BridgeChipLook::Found)],
            candidates: Vec::new(),
            candidate_count: 0,
        };
        show(run, None, window, cx)
    }),
    component("gpui.component.identifier-band.title-search", |window, cx| {
        let mut run = identified(BridgeChipLook::On);
        run.search = BridgeSearchStep::Searched {
            album: "Low Tide Hours".into(),
            artist: "Mara Quill".into(),
            chip: chip(BridgeChipLook::Found),
        };
        show(run, None, window, cx)
    }),
    component("gpui.component.identifier-band.catalog-numbers", |window, cx| {
        show(offered(), None, window, cx)
    }),
    component("gpui.component.identifier-band.catalog-numbers-shown", |window, cx| {
        let band = band(offered(), window, cx);
        band.update(cx, |band, cx| band.set_lists_catalog_candidates(true, cx));
        preview(div().w_full().child(band))
    }),
    component("gpui.component.identifier-band.isrcs", |window, cx| {
        show(with_isrcs(), None, window, cx)
    }),
    component("gpui.component.identifier-band.isrcs-shown", |window, cx| {
        let band = band(with_isrcs(), window, cx);
        // Under the middle of the ISRC chip's +10 button.
        popover_under(div().w_full().child(band).into_any_element(), isrcs(), 440., window, cx)
    }),
    component("gpui.component.identifier-band.reading", |window, cx| {
        let mut run = silent();
        run.disc_id = BridgeDiscIdStep::Reading;
        run.isrc = BridgeIsrcStep::Reading;
        show(run, None, window, cx)
    }),
    component("gpui.component.identifier-band.title-search-waiting", |window, cx| {
        let mut run = silent();
        run.search = BridgeSearchStep::Waiting {
            album: "Low Tide Hours".into(),
            artist: "Mara Quill".into(),
        };
        show(run, None, window, cx)
    }),
    component("gpui.component.identifier-band.reading-artwork", |window, cx| {
        let mut run = silent();
        run.reading_artwork = true;
        run.artwork_image = Some(BridgeArtworkImageNumber { position: 3, total: 9 });
        show(run, None, window, cx)
    }),
];

/// `element` with the popover that lists `values` hanging under it, its arrow pointing at
/// `middle` points from the element's left edge.
#[expect(
    clippy::disallowed_methods,
    reason = "the preview places its parts from the left, as its board does"
)]
pub(super) fn popover_under(
    element: AnyElement,
    values: Vec<String>,
    middle: f32,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = BaeShotLook::theme();
    let window_theme = band_window(window, cx).theme;
    let content = window.use_keyed_state("identifier-values", cx, |_, cx| {
        GpuiIdentifierValuesPopover::new(values, window_theme, cx)
    });
    let popover = GpuiPopover {
        theme,
        width: IDENTIFIER_VALUES_WIDTH,
        flush: false,
        arrow: PopoverArrow::FromRight { above_control: false, distance: ARROW_FROM_RIGHT },
        content: content.into_any_element(),
    };
    let face_width = IDENTIFIER_VALUES_WIDTH + (ThemeSpace::GROUP + ThemeSpace::LINE) * 2.;
    div()
        .size_full()
        .relative()
        .bg(theme.surfaces().elevated)
        .child(div().flex().w_full().child(element))
        .child(
            div()
                .absolute()
                .top(CHIP_HEIGHT + ThemeSpace::COMPACT)
                .left(px(middle) - (face_width - ARROW_FROM_RIGHT))
                .child(popover),
        )
        .into_any_element()
}

fn band(
    run: BridgeIdentifyRun,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Entity<GpuiIdentifierBand> {
    let parts = band_window(window, cx);
    window.use_keyed_state("identifier-band", cx, |window, cx| {
        GpuiIdentifierBand::new(run, actions(), parts, window, cx)
    })
}

/// Actions that go nowhere, as a shot takes no press.
pub(super) fn actions() -> IdentifierBandActions {
    IdentifierBandActions { edit: Rc::new(|_, _, _| {}), retry_failed: Rc::new(|_, _| {}) }
}

/// What the identifier components draw with in a shot.
pub(super) fn band_window(window: &mut Window, cx: &mut App) -> IdentifierBandWindow {
    let stack = stack(window, cx);
    let kept = window.use_keyed_state("identifier-window", cx, |_, cx| {
        let theme = GpuiWindowTheme::fixed(BaeShotLook::theme(), cx);
        (theme, cx.new(|_| BaeShotLook::strings()))
    });
    let (theme, strings) = kept.read(cx).clone();
    IdentifierBandWindow { theme, strings, stack }
}

fn show(
    run: BridgeIdentifyRun,
    width: Option<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let band = band(run, window, cx);
    let room = div().child(band);
    preview(match width {
        Some(width) => room.w(width),
        None => room.w_full(),
    })
}

/// A run of a folder that states nothing.
pub(super) fn silent() -> BridgeIdentifyRun {
    BridgeIdentifyRun {
        providers: Vec::new(),
        disc_id: BridgeDiscIdStep::Absent,
        barcode: BridgeBarcodeStep::Absent,
        catalog: BridgeCatalogStep::Numbers {
            rows: Vec::new(),
            candidates: Vec::new(),
            candidate_count: 0,
        },
        isrc: BridgeIsrcStep::Absent,
        search: BridgeSearchStep::NotNeeded,
        found_kinds: Vec::new(),
        reading_artwork: false,
        artwork_image: None,
    }
}

pub(super) fn chip(look: BridgeChipLook) -> BridgeChipState {
    BridgeChipState { look, trailing: BridgeChipTrailing::Nothing }
}

pub(super) fn value_row(value: &str, look: BridgeChipLook) -> BridgeSignalValueRow {
    BridgeSignalValueRow {
        value: value.into(),
        excluded: look == BridgeChipLook::Off,
        chip: chip(look),
    }
}

/// A Disc ID and a barcode, both in `look`.
fn identified(look: BridgeChipLook) -> BridgeIdentifyRun {
    let mut run = silent();
    run.disc_id = BridgeDiscIdStep::Read {
        discs: vec![BridgeDiscIdRow {
            disc_id: "v8n2Kq1Z…".into(),
            lookup: BridgeLookupState::NoMatch,
            chip: chip(look),
        }],
    };
    run.barcode = BridgeBarcodeStep::Rows { rows: vec![value_row("0 41234 56789 2", look)] };
    run
}

fn offered() -> BridgeIdentifyRun {
    let mut run = silent();
    run.catalog = BridgeCatalogStep::Numbers {
        rows: Vec::new(),
        candidates: ["HR-1042", "HR-1042-2"]
            .map(|value| BridgeCatalogCandidate { value: value.into() })
            .to_vec(),
        candidate_count: 2,
    };
    run
}

fn isrcs() -> Vec<String> {
    (1..=11).map(|number| format!("USHR192001{number:02}")).collect()
}

fn with_isrcs() -> BridgeIdentifyRun {
    let mut run = identified(BridgeChipLook::Found);
    let codes = isrcs();
    run.isrc = BridgeIsrcStep::Read {
        shown: codes[0].clone(),
        more_count: 10,
        isrcs: codes,
        lookup: BridgeLookupState::Found { count: 1 },
        chip: chip(BridgeChipLook::Found),
    };
    run
}
