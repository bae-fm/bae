//! A column of rows inside whatever scrolls it, which builds only the rows near the part of it
//! that shows.

use std::ops::Range;

use gpui::{
    point, px, relative, size, AnyElement, App, AvailableSpace, Bounds, Element, ElementId,
    GlobalElementId, InspectorElementId, LayoutId, Pixels, Style, Window,
};

/// How far past what shows rows are built, so that a scroll has the next ones ready.
const OVERDRAW: Pixels = px(136.);

/// Which of the rows of one kind a row is: rows of one kind are as tall as one another.
type Kind = Box<dyn Fn(usize) -> usize>;
type Draw = Box<dyn Fn(usize) -> AnyElement>;

pub(crate) struct ClippedRows {
    id: ElementId,
    count: usize,
    kind: Kind,
    draw: Draw,
}

impl ClippedRows {
    pub(crate) fn new(
        id: impl Into<ElementId>,
        count: usize,
        kind: impl Fn(usize) -> usize + 'static,
        draw: impl Fn(usize) -> AnyElement + 'static,
    ) -> Self {
        Self { id: id.into(), count, kind: Box::new(kind), draw: Box::new(draw) }
    }

    /// Where each row starts, then where the last one ends, from one measured row of each kind.
    fn starts(&self, window: &mut Window, cx: &mut App) -> Vec<Pixels> {
        let mut heights: Vec<(usize, Pixels)> = Vec::new();
        let mut starts = Vec::with_capacity(self.count + 1);
        let mut top = px(0.);
        starts.push(top);
        for row in 0..self.count {
            let kind = (self.kind)(row);
            let height = match heights.iter().find(|(measured, _)| *measured == kind) {
                Some((_, height)) => *height,
                None => {
                    let available = size(AvailableSpace::MinContent, AvailableSpace::MinContent);
                    let height = (self.draw)(row).layout_as_root(available, window, cx).height;
                    heights.push((kind, height));
                    height
                }
            };
            top += height;
            starts.push(top);
        }
        starts
    }
}

/// The rows between `top` and `bottom`, both measured from where the first row starts.
fn rows_between(starts: &[Pixels], top: Pixels, bottom: Pixels) -> Range<usize> {
    let count = starts.len() - 1;
    let first = starts[1..].partition_point(|end| *end <= top);
    let end = starts[..count].partition_point(|start| *start < bottom);
    first..end.max(first)
}

impl Element for ClippedRows {
    type RequestLayoutState = Vec<Pixels>;
    type PrepaintState = Vec<AnyElement>;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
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
    ) -> (LayoutId, Vec<Pixels>) {
        let starts = self.starts(window, cx);
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = starts[self.count].into();
        (window.request_layout(style, [], cx), starts)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        starts: &mut Vec<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let clip = window.content_mask().bounds;
        let top = clip.top() - bounds.top() - OVERDRAW;
        let bottom = clip.bottom() - bounds.top() + OVERDRAW;
        rows_between(starts, top, bottom)
            .map(|row| {
                let mut element = (self.draw)(row);
                let height = starts[row + 1] - starts[row];
                let available = size(
                    AvailableSpace::Definite(bounds.size.width),
                    AvailableSpace::Definite(height),
                );
                element.layout_as_root(available, window, cx);
                element.prepaint_at(bounds.origin + point(px(0.), starts[row]), window, cx);
                element
            })
            .collect()
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Vec<Pixels>,
        rows: &mut Vec<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        for row in rows {
            row.paint(window, cx);
        }
    }
}
