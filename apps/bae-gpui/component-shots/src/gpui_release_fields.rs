use bae_gpui_bae_kit::{
    theme::GpuiWindowTheme, BridgeBarcodeRow, BridgeDiscogsDetail, BridgeLabelRow, BridgeListPlace,
    BridgeMediaCount, BridgeMedium, BridgePackaging, BridgePressingFacts, BridgePressingOffers,
    BridgeRawBarcodeEdit, BridgeRawLabelEdit, BridgeRawPressingEdit, BridgeReleaseArea,
    BridgeReleaseStatus,
};
use bae_gpui_bae_kit_views::{GpuiMenuItem, MenuEntry, MenuKind};
use bae_gpui_components::EditingCommitCommands;
use bae_gpui_release_editing::{GpuiReleaseFields, ReleaseFieldWriter, ReleaseFieldsSetup};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{
    div, px, AnyElement, App, AppContext, IntoElement, ParentElement, Styled, Task, Window,
};

use crate::{
    gpui_menu::face,
    gpui_presentations::stack,
    scenes::{component, preview, ComponentDraw},
};

/// One row of the board.
#[derive(Clone, Copy)]
struct Row {
    year: &'static str,
    cd: bool,
    label: Option<(&'static str, &'static str)>,
    country: bool,
    barcode: Option<&'static str>,
    status: bool,
    packaging: bool,
    details: &'static [BridgeDiscogsDetail],
    off: bool,
}

const FILLED: Row = Row {
    year: "1992",
    cd: true,
    label: Some(("Harbor Records", "HR-1042")),
    country: true,
    barcode: Some("0 41234 56789 2"),
    status: true,
    packaging: true,
    details: &[BridgeDiscogsDetail::Remastered],
    off: false,
};

const EMPTY: Row = Row {
    year: "",
    cd: false,
    label: None,
    country: false,
    barcode: None,
    status: false,
    packaging: false,
    details: &[],
    off: false,
};

pub(super) const SCENES: [Scene<ComponentDraw>; 7] = [
    component("gpui.component.release-fields.filled", |w, cx| draw(FILLED, w, cx)),
    component("gpui.component.release-fields.several-details", |w, cx| {
        let details = &[BridgeDiscogsDetail::Remastered, BridgeDiscogsDetail::LimitedEdition];
        draw(Row { details, ..FILLED }, w, cx)
    }),
    component("gpui.component.release-fields.country-menu-open", country_menu_open),
    component("gpui.component.release-fields.partly-filled", |w, cx| {
        draw(Row { barcode: None, packaging: false, details: &[], ..FILLED }, w, cx)
    }),
    component("gpui.component.release-fields.long-values", |w, cx| {
        let label =
            Some(("Harbor Records and the Northern Sound Company", "HR-1042-2-REISSUE-DELUXE"));
        let details = &[
            BridgeDiscogsDetail::LimitedEdition,
            BridgeDiscogsDetail::Reissue,
            BridgeDiscogsDetail::Remastered,
        ];
        draw(Row { label, details, ..FILLED }, w, cx)
    }),
    component("gpui.component.release-fields.empty", |w, cx| draw(EMPTY, w, cx)),
    component("gpui.component.release-fields.off", |w, cx| {
        draw(Row { off: true, ..FILLED }, w, cx)
    }),
];

fn pressing(row: Row) -> BridgeRawPressingEdit {
    let labels = row.label.into_iter().map(|(name, catalog_number)| BridgeLabelRow {
        label: BridgeRawLabelEdit {
            id: "label-1".into(),
            name: name.into(),
            catalog_number: catalog_number.into(),
        },
        place: BridgeListPlace { labelled: true, adds_row: true },
        removal_name: name.into(),
    });
    let barcodes = row.barcode.into_iter().map(|barcode| BridgeBarcodeRow {
        barcode: BridgeRawBarcodeEdit { id: "barcode-1".into(), code: barcode.into() },
        place: BridgeListPlace { labelled: true, adds_row: true },
    });
    let media = row.cd.then_some(BridgeMediaCount { medium: BridgeMedium::Cd, count: 1 });
    BridgeRawPressingEdit {
        year: row.year.into(),
        labels: labels.collect(),
        barcodes: barcodes.collect(),
        facts: BridgePressingFacts {
            area: row.country.then(|| BridgeReleaseArea::Country { code: "US".into() }),
            media: media.into_iter().collect(),
            status: row.status.then_some(BridgeReleaseStatus::Official),
            packaging: row.packaging.then_some(BridgePackaging::JewelCase),
            discogs_details: row.details.to_vec(),
        },
        media_is_empty: !row.cd,
        discogs_details_are_empty: row.details.is_empty(),
    }
}

fn fields(row: Row, window: &mut Window, cx: &mut App) -> AnyElement {
    let stack = stack(window, cx);
    let fields = window.use_keyed_state("release-fields", cx, |window, cx| {
        let look = BaeShotLook::COMPONENT;
        let setup = ReleaseFieldsSetup {
            writer: ReleaseFieldWriter::new(|_, _, _| Task::ready(Ok(()))),
            commands: EditingCommitCommands::new(cx),
            stack,
            strings: cx.new(|_| look.strings()),
            theme: GpuiWindowTheme::fixed(look.theme(), cx),
        };
        let offers = BridgePressingOffers {
            media: vec![BridgeMedium::Cassette],
            discogs_details: vec![BridgeDiscogsDetail::Lp],
        };
        let mut fields = GpuiReleaseFields::new(setup, pressing(row), offers, window, cx);
        if row.off {
            fields.set_enabled(false, window, cx);
        }
        fields
    });
    div().w(px(560.)).child(fields).into_any_element()
}

fn draw(row: Row, window: &mut Window, cx: &mut App) -> AnyElement {
    preview(fields(row, window, cx)).into_any_element()
}

/// The Country menu drawn open under its value, with the countries the board lists.
#[expect(
    clippy::disallowed_methods,
    reason = "the preview places its parts from the left, as its board does"
)]
fn country_menu_open(window: &mut Window, cx: &mut App) -> AnyElement {
    let line = |title: &'static str| GpuiMenuItem::new(title, |_, _| {});
    let mut entries =
        vec![MenuEntry::Item(line("\u{2014}")), MenuEntry::Heading("Countries".into())];
    let countries = ["Canada", "Japan", "United Kingdom"].map(|title| MenuEntry::Item(line(title)));
    entries.extend(countries);
    entries.push(MenuEntry::Item(line("United States").checked(true)));
    let menu = face(entries, Some(5), MenuKind::Menu, cx);
    let fields = fields(FILLED, window, cx);
    preview(
        div()
            .relative()
            .child(fields)
            .child(div().absolute().top(px(175.5)).left(px(68.5)).flex().child(menu)),
    )
    .into_any_element()
}
