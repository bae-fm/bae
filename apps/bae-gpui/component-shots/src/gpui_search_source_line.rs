use bae_gpui_release_editing::{GpuiSearchSourceLine, SearchSourceStatus};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.search-source-line.searching", |_, cx| {
        draw("Discogs", SearchSourceStatus::Searching, cx)
    }),
    component("gpui.component.search-source-line.failed", |_, cx| {
        let focus = cx.focus_handle();
        let status = SearchSourceStatus::Failed {
            reason: "Discogs did not answer in time.".into(),
            retry_focus: &focus,
        };
        draw("Discogs", status, cx)
    }),
    component("gpui.component.search-source-line.another-catalog", |_, cx| {
        draw("MusicBrainz", SearchSourceStatus::Searching, cx)
    }),
];

fn draw(catalog: &'static str, status: SearchSourceStatus, cx: &App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    preview(GpuiSearchSourceLine { id: "source".into(), catalog: catalog.into(), status }.element(
        look.theme(),
        &look.strings(),
        |_, _| {},
        cx,
    ))
}
