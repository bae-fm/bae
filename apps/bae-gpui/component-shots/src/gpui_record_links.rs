use std::rc::Rc;

use bae_gpui_bae_kit::{BridgeCatalog, BridgeReleaseRecord};
use bae_gpui_components::GpuiRecordLinks;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, ParentElement, Pixels, Styled};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.record-links.two-catalogs", |_, _| draw(None)),
    component("gpui.component.record-links.wrapped", |_, _| draw(Some(px(112.)))),
];

fn draw(width: Option<Pixels>) -> AnyElement {
    let records = [BridgeCatalog::MusicBrainz, BridgeCatalog::Discogs]
        .map(|catalog| BridgeReleaseRecord {
            catalog,
            url: url::Url::parse("https://example.com/release").expect("a valid address"),
        })
        .into();
    let links = GpuiRecordLinks {
        records,
        theme: BaeShotLook::COMPONENT.theme(),
        open: Rc::new(|_, _, _| ()),
    };
    let frame = div().flex().flex_col();
    preview(match width {
        Some(width) => frame.w(width).child(links),
        None => frame.child(links),
    })
}
