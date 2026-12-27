use bae_gpui_bae_kit::{
    BridgeDiscogsDetail, BridgeIdentifierKind, BridgeMedium, BridgePressing, BridgeRegion,
    BridgeReleaseArea,
};
use bae_gpui_fixtures::pressings;
use bae_gpui_release_editing::{GpuiReleaseCard, GpuiReleaseGroup};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App, Window};

use crate::{
    gpui_pressing_table::{actions, table},
    scenes::{board_picture, component, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.release-group.one-pressing", |window, cx| {
        draw(vec![selected_cd()], None, window, cx)
    }),
    component("gpui.component.release-group.several-pressings", |window, cx| {
        draw(several(), None, window, cx)
    }),
    component("gpui.component.release-group.data-from-discogs", |window, cx| {
        draw(several(), Some("https://www.discogs.com/master/1"), window, cx)
    }),
];

fn several() -> Vec<BridgePressing> {
    vec![selected_cd(), european_cd(), lp_reissue()]
}

fn selected_cd() -> BridgePressing {
    BridgePressing {
        chosen: true,
        agreements: Some(pressings::agreements()),
        ..pressings::pressing(pressings::cd())
    }
}

/// The 1992 CD as Europe's pressing, which the folder's barcode agrees with.
fn european_cd() -> BridgePressing {
    let listed = pressings::Listed {
        id: "hr-1042-eu",
        area: Some(BridgeReleaseArea::Region { region: BridgeRegion::Europe }),
        details: vec![BridgeDiscogsDetail::ClubEdition],
        ..pressings::cd()
    };
    let mut agreements = pressings::agrees_in_nothing(None);
    agreements.barcode = true;
    BridgePressing { agreements: Some(agreements), ..pressings::pressing(listed) }
}

/// The 2014 LP reissue, which the library holds.
fn lp_reissue() -> BridgePressing {
    let listed = pressings::Listed {
        id: "hrlp-1042",
        year: Some(2014),
        catalog: "HRLP-1042",
        area: None,
        medium: BridgeMedium::Vinyl,
        details: vec![BridgeDiscogsDetail::Reissue],
        ..pressings::cd()
    };
    BridgePressing { in_library: true, ..pressings::pressing(listed) }
}

/// The card over `rows`, with `discogs_page` as the page its Discogs data notice opens.
fn draw(
    rows: Vec<BridgePressing>,
    discogs_page: Option<&str>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let kinds = [BridgeIdentifierKind::DiscId, BridgeIdentifierKind::Barcode];
    let mut group = pressings::low_tide_hours(&["Low Tide Hours"], rows.clone());
    group.sections[0].discogs_page =
        discogs_page.map(|page| page.parse().expect("a fixed address parses"));
    let actions = actions(window, cx);
    let look = BaeShotLook::COMPONENT;
    table(
        &kinds,
        &rows,
        |columns, window, cx| {
            let art = GpuiReleaseCard::artwork(look.theme());
            let picture = board_picture("Low Tide Hours", art.side, window, cx);
            let drawn = GpuiReleaseGroup {
                group: &group,
                cover: art.face(Some(picture), None, cx),
                shows_narrowed_out: false,
                importing: false,
                loading: None,
                failure: None,
                actions: &actions,
                theme: look.theme(),
            };
            drawn.element(columns, &look.strings(), window, cx).into_iter().collect()
        },
        window,
        cx,
    )
}
