//! The playlist sheets of a window.

use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, theme::GpuiWindowTheme};
use bae_gpui_bae_kit_services::{Library, LibrarySessionHandle};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_services::ui_store::{PresentationId, UiStore};
use gpui::{Context, Entity, Window};

use crate::{playlist_sheet::PlaylistSheet, PlaylistSheetParts};

/// Opens over its window each sheet that `UiStore` asks for: *New playlist*, which the side
/// pane and a track's menu ask for, and *Edit playlist*, which a playlist's page asks for.
pub struct GpuiPlaylistSheets<H: LibrarySessionHandle> {
    parts: PlaylistSheetParts<H>,
    /// The requests whose sheet is open.
    opened: Vec<PresentationId>,
}

impl<H: LibrarySessionHandle> GpuiPlaylistSheets<H> {
    pub fn new(
        library: Rc<Library<H>>,
        ui: Entity<UiStore>,
        unanswered: UnansweredCount,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        stack: Entity<Presentations>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe_in(&ui, window, |sheets, _, window, cx| sheets.follow(window, cx)).detach();
        let parts = PlaylistSheetParts { library, ui, unanswered, strings, theme, stack };
        let mut sheets = Self { parts, opened: Vec::new() };
        sheets.follow(window, cx);
        sheets
    }

    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let asked: Vec<_> = self
            .parts
            .ui
            .read(cx)
            .sheets()
            .iter()
            .map(|sheet| (sheet.id, sheet.request.clone()))
            .collect();
        self.opened.retain(|opened| asked.iter().any(|(id, _)| id == opened));
        for (id, request) in asked {
            if !self.opened.contains(&id) {
                self.opened.push(id);
                PlaylistSheet::present(id, request, self.parts.clone(), window, cx);
            }
        }
    }
}
