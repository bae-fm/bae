use std::rc::Rc;

use bae_gpui_bae_kit::{BridgeCatalogArtistMatch, BridgeCatalogSays};
use bae_gpui_library_browse::GpuiCatalogMatches;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, AppContext, IntoElement, ParentElement, Styled, Window};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.catalog-matches.three-matches", draw)];

fn draw(_: &mut Window, cx: &mut App) -> AnyElement {
    let found = |name: &str, says: &str, years: Option<(&str, &str)>, record_id: &str| {
        BridgeCatalogArtistMatch {
            record_id: record_id.into(),
            name: name.into(),
            says: BridgeCatalogSays::MusicBrainz {
                disambiguation: Some(says.into()),
                kind: None,
                country: None,
                begin: years.map(|(begin, _)| begin.into()),
                end: years.map(|(_, end)| end.into()),
            },
        }
    };
    let matches = vec![
        found("Juno Vale", "Norwegian singer and pianist, born 1974", None, "7d1c0e52"),
        found("Juno Vale", "Drummer from Leeds", None, "3a9f21b0"),
        found("Juno Vale & the Low Hours", "Band", Some(("2012", "2016")), "c48e7d11"),
    ];
    let matches = GpuiCatalogMatches {
        matches,
        selected: Some("7d1c0e52".into()),
        pick: Rc::new(|_, _, _| ()),
        strings: cx.new(|_| BaeShotLook::COMPONENT.strings()),
        theme: BaeShotLook::COMPONENT.theme(),
    };
    preview(div().w(px(440.)).child(matches.into_any_element()))
}
