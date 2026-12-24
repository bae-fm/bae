//! The copy of a track's row that follows the pointer while the row is dragged.

use bae_gpui_album_tracks::{GpuiTrackRow, TrackRowLift, TrackRowListed};
use bae_gpui_bae_kit::{theme::GpuiTheme, BridgeListedTrack, ImageTurn};
use bae_gpui_bae_kit_services::{ImageCore, ImageStore, LibraryCalls, LibrarySessionHandle};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave};
use gpui::{
    div, Context, InteractiveElement, IntoElement, ParentElement, Pixels, Render, Styled, Window,
};

use super::ListedTrackActions;

pub struct TrackRowDragCopy<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave, I: ImageCore> {
    track: BridgeListedTrack,
    /// How wide the dragged row is drawn.
    width: Pixels,
    actions: ListedTrackActions<H, C, E>,
    images: ImageStore<I>,
}

impl<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave, I: ImageCore>
    TrackRowDragCopy<H, C, E, I>
{
    pub fn new(
        track: BridgeListedTrack,
        width: Pixels,
        actions: ListedTrackActions<H, C, E>,
        images: ImageStore<I>,
    ) -> Self {
        Self { track, width, actions, images }
    }
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave, I: ImageCore> Render
    for TrackRowDragCopy<H, C, E, I>
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme: GpuiTheme = self.actions.theme().read(cx).theme();
        let listed =
            TrackRowListed { who: None, lift: TrackRowLift::Dragging, bleed: false, remove: None };
        let row = self.actions.strings().clone().update(cx, |strings, cx| {
            let row = GpuiTrackRow::listed("row-drag", &self.track, None, listed, strings);
            row.load(ImageTurn::Visible, &self.images, theme, strings, window, cx)
        });
        div().w(self.width).debug_selector(|| "track-row-drag".into()).child(row)
    }
}
