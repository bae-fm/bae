use std::rc::Rc;

use bae_gpui_bae_kit::{BridgeLinkedRecord, BridgeLookupCatalog};
use bae_gpui_library_browse::GpuiLinkedRecords;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, AppContext, IntoElement, ParentElement, Styled, Window};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.linked-records.one-record", |_, cx| {
        draw(
            vec![record(BridgeLookupCatalog::Discogs, "284731")],
            vec![BridgeLookupCatalog::MusicBrainz],
            cx,
        )
    }),
    component("gpui.component.linked-records.every-catalog-linked", |_, cx| {
        let records = vec![
            record(BridgeLookupCatalog::Discogs, "284731"),
            record(BridgeLookupCatalog::MusicBrainz, "7d1c0e52"),
        ];
        draw(records, Vec::new(), cx)
    }),
];

fn record(catalog: BridgeLookupCatalog, record_id: &str) -> BridgeLinkedRecord {
    BridgeLinkedRecord {
        catalog,
        record_id: record_id.into(),
        url: "https://example.com/artist".into(),
    }
}

fn draw(
    linked: Vec<BridgeLinkedRecord>,
    unlinked: Vec<BridgeLookupCatalog>,
    cx: &mut App,
) -> AnyElement {
    let records = GpuiLinkedRecords {
        linked,
        unlinked,
        open: Rc::new(|_, _, _| ()),
        link: Rc::new(|_, _, _| ()),
        strings: cx.new(|_| BaeShotLook::COMPONENT.strings()),
        theme: BaeShotLook::COMPONENT.theme(),
    };
    preview(div().w(px(560.)).child(records.into_any_element()))
}
