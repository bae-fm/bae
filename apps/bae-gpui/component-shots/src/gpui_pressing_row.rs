use bae_gpui_bae_kit::{
    BridgeCatalog, BridgeCatalogApplyStep, BridgeDiscogsDetail, BridgeIdentifierKind,
    BridgeLookupCatalog, BridgePressing, BridgeTextStatement, BridgeYearStatement,
};
use bae_gpui_fixtures::pressings;
use bae_gpui_release_editing::GpuiPressingRow;
use bae_gpui_services::candidate_picks::LoadingPick;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App, Window};

use crate::{
    gpui_pressing_table::{actions, table},
    scenes::{component, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 9] = [
    component("gpui.component.pressing-row.plain", |window, cx| draw(club_cd(), window, cx)),
    component("gpui.component.pressing-row.matches", |window, cx| {
        let row = BridgePressing { agreements: Some(pressings::agreements()), ..club_cd() };
        draw(row, window, cx)
    }),
    component("gpui.component.pressing-row.selected", |window, cx| {
        draw(BridgePressing { chosen: true, ..club_cd() }, window, cx)
    }),
    component("gpui.component.pressing-row.in-library", |window, cx| {
        draw(BridgePressing { in_library: true, ..club_cd() }, window, cx)
    }),
    component("gpui.component.pressing-row.records-differ", |window, cx| {
        draw(differing(), window, cx)
    }),
    component("gpui.component.pressing-row.notes", |window, cx| {
        let note = BridgeTextStatement { text: "first pressing".into(), catalogs: Vec::new() };
        let agreements = Some(pressings::agrees_in_nothing(Some(vec![note])));
        draw(BridgePressing { agreements, ..club_cd() }, window, cx)
    }),
    component("gpui.component.pressing-row.year-unknown", |window, cx| {
        draw(BridgePressing { years: Vec::new(), ..club_cd() }, window, cx)
    }),
    component("gpui.component.pressing-row.reading-from-a-catalog", |window, cx| {
        let row = BridgePressing { chosen: true, ..club_cd() };
        let step = BridgeCatalogApplyStep::ReadingRelease { catalog: BridgeCatalog::Discogs };
        let release = row.pick.record.clone();
        let loading = LoadingPick { release: &release, step: Some(&step) };
        draw_read(row, Some(&loading), window, cx)
    }),
    component("gpui.component.pressing-row.reading-in-full", |window, cx| {
        let row = BridgePressing { chosen: true, pick_being_read: true, ..club_cd() };
        draw(row, window, cx)
    }),
];

/// The 1992 CD as a club edition.
fn club_cd() -> BridgePressing {
    pressings::pressing(pressings::Listed {
        details: vec![BridgeDiscogsDetail::ClubEdition],
        ..pressings::cd()
    })
}

/// The same CD where MusicBrainz and Discogs state its year differently.
fn differing() -> BridgePressing {
    let year = |year, catalog| BridgeYearStatement { year, catalogs: vec![catalog] };
    let years = vec![
        year(1992, BridgeLookupCatalog::MusicBrainz),
        year(1993, BridgeLookupCatalog::Discogs),
    ];
    BridgePressing { years, ..club_cd() }
}

fn draw(row: BridgePressing, window: &mut Window, cx: &mut App) -> AnyElement {
    draw_read(row, None, window, cx)
}

fn draw_read(
    row: BridgePressing,
    loading: Option<&LoadingPick>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let kinds = [
        BridgeIdentifierKind::DiscId,
        BridgeIdentifierKind::Barcode,
        BridgeIdentifierKind::Catalog,
    ];
    let actions = actions(window, cx);
    let look = BaeShotLook::COMPONENT;
    table(
        &kinds,
        std::slice::from_ref(&row),
        |columns, window, cx| {
            let drawn = GpuiPressingRow {
                pressing: &row,
                importing: false,
                loading,
                failure: None,
                actions: &actions,
                theme: look.theme(),
            };
            vec![drawn.element(columns, &look.strings(), window, cx)]
        },
        window,
        cx,
    )
}
