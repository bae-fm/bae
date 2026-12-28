use std::rc::Rc;

use bae_gpui_playback_panes::GpuiSidePaneHeader;
use bae_gpui_playlists::{GpuiPlaylistsPaneLead, PlaylistsPaneShown};
use bae_gpui_services::ui_store::SidePaneTab;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, AnyElement, App, ParentElement, Styled, Window};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.side-pane-header.queue", |window, cx| {
        draw(SidePaneTab::Queue, false, window, cx)
    }),
    component("gpui.component.side-pane-header.playlists", |window, cx| {
        draw(SidePaneTab::Playlists, false, window, cx)
    }),
    component("gpui.component.side-pane-header.playlist-open", |window, cx| {
        draw(SidePaneTab::Playlists, true, window, cx)
    }),
    component("gpui.component.side-pane-header.history", |window, cx| {
        draw(SidePaneTab::History, false, window, cx)
    }),
];

fn draw(tab: SidePaneTab, open: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let header = header(tab, open, window, cx);
    preview(div().w_full().child(header))
}

/// The head on `tab`, with the lead the Playlists tab starts it with: `open` while a playlist is.
pub(super) fn header(
    tab: SidePaneTab,
    open: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let strings = BaeShotLook::strings();
    let lead = (tab == SidePaneTab::Playlists).then(|| {
        let shown = if open {
            PlaylistsPaneShown::Playlist { on_back: Rc::new(|_, _| {}) }
        } else {
            PlaylistsPaneShown::List { can_create: true, on_new: Rc::new(|_, _| {}) }
        };
        GpuiPlaylistsPaneLead { shown }.element(
            &cx.focus_handle(),
            BaeShotLook::theme(),
            &strings,
            cx,
        )
    });
    GpuiSidePaneHeader {
        tab,
        lead,
        select: Rc::new(|_, _, _| {}),
        close: Rc::new(|_, _| {}),
        close_focus: &cx.focus_handle(),
        theme: BaeShotLook::theme(),
    }
    .element(&strings, window, cx)
}
