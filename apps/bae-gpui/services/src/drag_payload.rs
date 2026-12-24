use std::{
    cell::Cell,
    future::Future,
    rc::{Rc, Weak},
};

use bae_gpui_bae_kit::{
    BridgeError, BridgeQueueEntry, BridgeQueueLane, BridgeSortCriterion, BridgeTrackChoice,
    BridgeTrackList,
};
use bae_gpui_bae_kit_services::{Library, LibraryCalls, LibrarySessionHandle};

/// The open library keeps this token. Closing it invalidates the drags it started.
#[derive(Default)]
pub struct DragSession(Rc<()>);

impl DragSession {
    /// Whether a drag that kept `session` began in this library.
    fn started(&self, session: &Weak<()>) -> bool {
        session.ptr_eq(&Rc::downgrade(&self.0))
    }
}

pub struct AlbumDragPayload {
    session: Weak<()>,
    choice: BridgeTrackChoice,
    sort: Vec<BridgeSortCriterion>,
    grouped: bool,
}

impl AlbumDragPayload {
    pub fn new(
        session: &DragSession,
        albums: Vec<String>,
        sort: Vec<BridgeSortCriterion>,
        grouped: bool,
    ) -> Option<Self> {
        if albums.is_empty() {
            return None;
        }
        Some(Self {
            session: Rc::downgrade(&session.0),
            choice: BridgeTrackChoice::Albums { album_ids: albums },
            sort,
            grouped,
        })
    }

    pub fn choice(&self) -> &BridgeTrackChoice {
        &self.choice
    }

    pub fn resolve<H: LibrarySessionHandle + LibraryCalls>(
        &self,
        destination: &DragSession,
        library: &Library<H>,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<H> {
        let query = destination.started(&self.session).then(|| {
            library.track_ids_of_choices(vec![self.choice.clone()], self.sort.clone(), self.grouped)
        });
        resolve(self.session.clone(), query)
    }
}

pub struct TrackDragPayload {
    session: Weak<()>,
    choice: BridgeTrackChoice,
}

impl TrackDragPayload {
    pub fn new(session: &DragSession, tracks: Vec<String>, list: BridgeTrackList) -> Option<Self> {
        let choice = match tracks.as_slice() {
            [] => return None,
            [track_id] => BridgeTrackChoice::Track { track_id: track_id.clone() },
            _ => BridgeTrackChoice::Picked { list, track_ids: tracks },
        };
        Some(Self { session: Rc::downgrade(&session.0), choice })
    }

    pub fn choice(&self) -> &BridgeTrackChoice {
        &self.choice
    }

    pub fn resolve<H: LibrarySessionHandle + LibraryCalls>(
        &self,
        destination: &DragSession,
        library: &Library<H>,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<H> {
        // A track choice carries its own source order. Grid sort applies to album choices.
        let query = destination
            .started(&self.session)
            .then(|| library.track_ids_of_choices(vec![self.choice.clone()], Vec::new(), false));
        resolve(self.session.clone(), query)
    }
}

/// A drag of one queue entry, which moves it within its lane or puts its track
/// in Up next.
pub struct QueueEntryDragPayload {
    session: Weak<()>,
    pub lane: BridgeQueueLane,
    pub entry: BridgeQueueEntry,
    /// The entry's index among its lane's entries as the table last drew its
    /// row, which playback moves while the drag goes on.
    pub from: Rc<Cell<usize>>,
}

impl QueueEntryDragPayload {
    pub fn new(
        session: &DragSession,
        lane: BridgeQueueLane,
        entry: BridgeQueueEntry,
        from: Rc<Cell<usize>>,
    ) -> Self {
        Self { session: Rc::downgrade(&session.0), lane, entry, from }
    }

    /// Whether the drag began in `destination`'s open library.
    pub fn began_in(&self, destination: &DragSession) -> bool {
        destination.started(&self.session)
    }
}

async fn resolve<F>(source: Weak<()>, query: Option<F>) -> Result<Vec<String>, BridgeError>
where
    F: Future<Output = Result<Vec<String>, BridgeError>> + 'static,
{
    let Some(query) = query.filter(|_| source.strong_count() > 0) else {
        return Err(BridgeError::Cancelled);
    };
    let tracks = query.await;
    if source.strong_count() == 0 {
        return Err(BridgeError::Cancelled);
    }
    tracks
}
