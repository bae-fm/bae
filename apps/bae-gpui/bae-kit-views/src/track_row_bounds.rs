//! Where an album's detail draws the rows of its tracks, which the album grid
//! reads to scroll a revealed track into view.

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use gpui::{Bounds, Pixels, Point};

/// The bounds of the track rows one detail view has drawn, from the view's top
/// left corner. The grid makes one for each view it builds. A row the view
/// doesn't draw again keeps its bounds, which don't change as the view moves.
#[derive(Clone, Default)]
pub struct TrackRowBounds(Rc<RefCell<Drawn>>);

#[derive(Default)]
struct Drawn {
    /// Where the view is being drawn in the window.
    origin: Point<Pixels>,
    rows: HashMap<String, Bounds<Pixels>>,
}

impl TrackRowBounds {
    /// The view is about to prepaint at `origin` in the window.
    pub fn draw_at(&self, origin: Point<Pixels>) {
        self.0.borrow_mut().origin = origin;
    }

    /// The view prepaints the row of `track_id` at `bounds` in the window.
    pub fn report(&self, track_id: &str, mut bounds: Bounds<Pixels>) {
        let mut drawn = self.0.borrow_mut();
        bounds.origin -= drawn.origin;
        drawn.rows.insert(track_id.to_owned(), bounds);
    }

    /// Where the row of `track_id` is in the view, once the view has drawn it.
    pub fn row(&self, track_id: &str) -> Option<Bounds<Pixels>> {
        self.0.borrow().rows.get(track_id).copied()
    }
}
