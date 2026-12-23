use std::{collections::BTreeSet, ops::Range};

use gpui::{
    point, relative, size, AnyElement, AnyView, App, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, Style, StyleRefinement, Styled, Window,
};

/// The rows in a block: a column draws whole blocks, one beyond each edge of the
/// visible part.
const BLOCK: usize = 10;

/// Gives the view of the row at an index, built by the first draw that calls for
/// it.
pub(crate) type RowView = Box<dyn FnMut(usize, &mut App) -> AnyView>;

/// One column of the track list, as tall as all its rows, which draws the rows
/// near the visible part of the page's scroll, and the row that core places the
/// request's track at. A scroll draws the rows it lacks.
pub(crate) struct TrackColumn {
    pub row_height: Pixels,
    pub count: usize,
    pub reveal: Option<usize>,
    pub row: RowView,
    /// Takes where the row at an index is drawn.
    pub drawn: Box<dyn Fn(usize, Bounds<Pixels>)>,
}

impl TrackColumn {
    /// The rows that `visible` reaches, widened to whole blocks and a block beyond
    /// each edge.
    fn near(&self, bounds: Bounds<Pixels>, visible: Bounds<Pixels>) -> Range<usize> {
        let visible = bounds.intersect(&visible);
        if visible.is_empty() {
            return 0..0;
        }
        let row = f32::from(self.row_height);
        let first = (f32::from(visible.top() - bounds.top()) / row).floor() as usize;
        let end = (f32::from(visible.bottom() - bounds.top()) / row).ceil() as usize;
        let start = (first / BLOCK * BLOCK).saturating_sub(BLOCK);
        start.min(self.count)..((end / BLOCK + 2) * BLOCK).min(self.count)
    }
}

impl Element for TrackColumn {
    type RequestLayoutState = ();
    type PrepaintState = Vec<AnyElement>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = (self.row_height * self.count as f32).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let mut rows: BTreeSet<usize> = self.near(bounds, window.content_mask().bounds).collect();
        rows.extend(self.reveal);
        rows.into_iter()
            .map(|index| {
                let origin = bounds.origin + point(Pixels::ZERO, self.row_height * index as f32);
                let row_size = size(bounds.size.width, self.row_height);
                let style = StyleRefinement::default().w(row_size.width).h(row_size.height);
                let mut row = (self.row)(index, cx).cached(style).into_any_element();
                row.prepaint_as_root(origin, row_size.into(), window, cx);
                (self.drawn)(index, Bounds::new(origin, row_size));
                row
            })
            .collect()
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        rows: &mut Vec<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        for row in rows {
            row.paint(window, cx);
        }
    }
}
