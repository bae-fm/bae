//! What starts the side pane's top on the Playlists tab: the Mac's
//! `PlaylistsPaneLead`.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiThemeIcon, GpuiWindowTheme},
    BridgeTrackList,
};
use bae_gpui_bae_kit_services::LibraryProjectionStore;
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, ButtonAction, WindowAction,
};
use bae_gpui_components::{GpuiBackButton, GpuiIconButton, IconButtonLook};
use bae_gpui_services::ui_store::{SheetRequest, UiStore};
use gpui::{AnyElement, Context, Entity, FocusHandle, IntoElement, Render, Window};

/// The + that makes a playlist over the list, or the button back to the list
/// while a playlist is open.
pub(crate) struct GpuiPlaylistsPaneLead {
    pub shown: PlaylistsPaneShown,
}

/// What the tab shows under its lead.
pub(crate) enum PlaylistsPaneShown {
    List { can_create: bool, on_new: WindowAction },
    Playlist { on_back: WindowAction },
}

impl GpuiPlaylistsPaneLead {
    pub(crate) fn element(
        self,
        focus: &FocusHandle,
        theme: bae_gpui_bae_kit::theme::GpuiTheme,
        strings: &Strings,
        cx: &gpui::App,
    ) -> AnyElement {
        match self.shown {
            PlaylistsPaneShown::List { can_create, on_new } => GpuiIconButton {
                control: Control::new(
                    "new-playlist",
                    text!(strings, Localizable, "New playlist…"),
                    focus,
                )
                .enabled(can_create),
                icon: "add.svg",
                icon_size: GpuiThemeIcon::SMALL,
                help: None,
                value: None,
                look: IconButtonLook::Hover { active: false, faint: false },
                theme,
            }
            .element(ButtonAction::Press, move |window, cx| on_new(window, cx), cx),
            PlaylistsPaneShown::Playlist { on_back } => GpuiBackButton::element(
                "playlists-back",
                Some(&text!(strings, Localizable, "Playlists")),
                focus,
                theme,
                strings,
                move |window, cx| on_back(window, cx),
                cx,
            ),
        }
    }
}

/// Reads the stores for `GpuiPlaylistsPaneLead`. The + is off until core says
/// the person can make a playlist, which one with no profile cannot.
pub struct GpuiPlaylistsPaneLeadContainer {
    ui: Entity<UiStore>,
    projections: Entity<LibraryProjectionStore>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    focus: FocusHandle,
}

impl GpuiPlaylistsPaneLeadContainer {
    pub fn new(
        ui: Entity<UiStore>,
        projections: Entity<LibraryProjectionStore>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&ui, |_, _, cx| cx.notify()).detach();
        cx.observe(&projections, |_, _, cx| cx.notify()).detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        Self { ui, projections, strings, theme, focus: cx.focus_handle() }
    }
}

impl Render for GpuiPlaylistsPaneLeadContainer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let ui = self.ui.clone();
        let shown = if self.ui.read(cx).open_playlist_id().is_some() {
            PlaylistsPaneShown::Playlist {
                on_back: Rc::new(move |_, cx| ui.update(cx, |ui, cx| ui.close_playlist(cx))),
            }
        } else {
            let permission = self.projections.read(cx).can_create_playlist().answer().flatten();
            PlaylistsPaneShown::List {
                can_create: permission.is_some_and(|permission| permission.can_create),
                on_new: Rc::new(move |_, cx| {
                    let list = BridgeTrackList::Release;
                    let request = SheetRequest::NewPlaylist { list, tracks: Vec::new() };
                    ui.update(cx, |ui, cx| ui.present_sheet(request, cx));
                }),
            }
        };
        GpuiPlaylistsPaneLead { shown }.element(
            &self.focus,
            self.theme.read(cx).theme(),
            self.strings.read(cx),
            cx,
        )
    }
}
