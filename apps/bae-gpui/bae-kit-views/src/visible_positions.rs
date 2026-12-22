use std::{cell::RefCell, ops::Range, rc::Rc};

use gpui::{canvas, App, IntoElement, Pixels, Styled};

/// Final layout positions of visible data, including the partially clipped rows.
pub struct VisibleData {
    pub positions: Range<usize>,
    pub top_position: usize,
    pub top_offset: Pixels,
}

type Report = dyn Fn(VisibleData, &mut App);

/// Build one reporter for a list layout and add a marker to each mounted row or grid row.
#[derive(Clone)]
pub struct VisiblePositions {
    painted: Rc<RefCell<Option<VisibleData>>>,
    item_count: usize,
    report: Rc<Report>,
}

impl VisiblePositions {
    pub fn new(item_count: usize, report: impl Fn(VisibleData, &mut App) + 'static) -> Self {
        Self { painted: Rc::default(), item_count, report: Rc::new(report) }
    }

    /// Supply logical data indices. Flipped uniform lists already pass logical indices to their builder.
    /// A grid row supplies the positions of the items it contains.
    pub fn marker(&self, mut positions: Range<usize>) -> impl IntoElement {
        positions.end = positions.end.min(self.item_count);
        let painted = self.painted.clone();
        let report = self.report.clone();
        canvas(
            |_, window, _| window.content_mask().bounds,
            move |bounds, clip, window, cx| {
                let clip = clip.intersect(&window.content_mask().bounds);
                if positions.is_empty() || !bounds.intersects(&clip) {
                    return;
                }
                let top_offset = bounds.origin.y - clip.origin.y;
                let mut data = painted.borrow_mut();
                if let Some(data) = data.as_mut() {
                    if top_offset < data.top_offset {
                        data.top_offset = top_offset;
                        data.top_position = positions.start;
                    }
                    data.positions.start = data.positions.start.min(positions.start);
                    data.positions.end = data.positions.end.max(positions.end);
                } else {
                    *data =
                        Some(VisibleData { top_position: positions.start, positions, top_offset });
                    let painted = painted.clone();
                    cx.defer(move |cx| {
                        let data = painted.borrow_mut().take();
                        if let Some(data) = data {
                            report(data, cx);
                        }
                    });
                }
            },
        )
        .absolute()
        .inset_0()
    }
}
