use bae_gpui_bae_kit::BridgeSharing;
use bae_gpui_playlists::GpuiPlaylistPage;
use bae_gpui_shots_harness::Scene;
use gpui::{div, px, AnyElement, App, ListAlignment, ListState, ParentElement, Styled, Window};

use crate::{
    gpui_playlist_header::header,
    scenes::{component, preview, preview_slot, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.playlist-page.only-me", |window, cx| {
        draw(Some(BridgeSharing::Private), false, window, cx)
    }),
    component("gpui.component.playlist-page.everyone", |window, cx| {
        draw(Some(BridgeSharing::Household), false, window, cx)
    }),
    component("gpui.component.playlist-page.no-options", |window, cx| {
        draw(None, false, window, cx)
    }),
    component("gpui.component.playlist-page.options-open", |window, cx| {
        draw(Some(BridgeSharing::Private), true, window, cx)
    }),
];

fn draw(
    sharing: Option<BridgeSharing>,
    open: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    // The head and the slot that stands for the tracks.
    let list = window
        .use_keyed_state("page-list", cx, |_, _| ListState::new(2, ListAlignment::Top, px(0.)));
    let list = list.read(cx).clone();
    let page = GpuiPlaylistPage { list }.element(
        move |window, cx| header(sharing, open, window, cx),
        |_, _, cx| preview_slot("Tracks", cx),
    );
    preview(div().size_full().child(page))
}
