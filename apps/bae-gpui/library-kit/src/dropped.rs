//! What a drag of albums or tracks drops on the queue or a playlist.

use std::{future::Future, pin::Pin, rc::Rc};

use bae_gpui_album_grid::AlbumDrag;
use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_services::{Library, LibraryCalls, LibrarySessionHandle};
use bae_gpui_services::drag_payload::DragSession;
use gpui::{App, Bounds, DragMoveEvent, InteractiveElement, Pixels, Point, Window};

use crate::TrackDrag;

/// What a drop carries.
pub enum Dropped {
    Albums(AlbumDrag),
    Tracks(TrackDrag),
}

/// The read of the tracks a drop names.
pub type DroppedTracks = Pin<Box<dyn Future<Output = Result<Vec<String>, BridgeError>>>>;

impl Dropped {
    /// The tracks the drop names in the library `destination` belongs to; a
    /// drag from a closed library names none.
    pub fn tracks<H: LibrarySessionHandle + LibraryCalls>(
        &self,
        destination: &DragSession,
        library: &Library<H>,
    ) -> DroppedTracks {
        match self {
            Dropped::Albums(drag) => Box::pin(drag.resolve(destination, library)),
            Dropped::Tracks(drag) => Box::pin(drag.resolve(destination, library)),
        }
    }

    /// Take the albums and tracks dropped on `view`.
    pub fn take_on<V: InteractiveElement>(
        view: V,
        take: impl Fn(Dropped, &mut Window, &mut App) + 'static,
    ) -> V {
        let take = Rc::new(take);
        let albums = take.clone();
        view.on_drop(move |drag: &TrackDrag, window, cx| {
            take(Dropped::Tracks(drag.clone()), window, cx);
        })
        .on_drop(move |drag: &AlbumDrag, window, cx| {
            albums(Dropped::Albums(drag.clone()), window, cx);
        })
    }

    /// Tell `over` where the pointer is, and where `view` is, at each move of a
    /// drag of albums or tracks, over the view or not.
    pub fn follow_on<V: InteractiveElement>(
        view: V,
        over: impl Fn(Bounds<Pixels>, Point<Pixels>, &mut App) + 'static,
    ) -> V {
        let over = Rc::new(over);
        let albums = over.clone();
        view.on_drag_move(move |event: &DragMoveEvent<TrackDrag>, _, cx| {
            over(event.bounds, event.event.position, cx);
        })
        .on_drag_move(move |event: &DragMoveEvent<AlbumDrag>, _, cx| {
            albums(event.bounds, event.event.position, cx);
        })
    }
}
