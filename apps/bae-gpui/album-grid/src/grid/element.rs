//! The one element that draws the grid: it places the heading at the top of its
//! area, and under it the elements of the rows near the view.

use bae_gpui_bae_kit::text_direction::TextDirection;
use bae_gpui_bae_kit_services::ImageCore;
use gpui::{
    point, px, size, AnyElement, App, AvailableSpace, Bounds, ContentMask, Element, ElementId,
    Entity, GlobalElementId, InspectorElementId, LayoutId, Pixels, Style, Window,
};

use super::{
    cards::{Layer, RING_REACH},
    GpuiAlbumGrid,
};

pub(super) struct GridElement<H: ImageCore> {
    grid: Entity<GpuiAlbumGrid<H>>,
}

impl<H: ImageCore> GridElement<H> {
    pub(super) fn new(grid: Entity<GpuiAlbumGrid<H>>) -> Self {
        Self { grid }
    }
}

pub(super) struct Built {
    /// What listens to the pointer under the heading.
    listening: AnyElement,
    heading: Option<AnyElement>,
    /// The elements of the rows in the order they paint.
    rows: Vec<BuiltElement>,
}

struct BuiltElement {
    layer: Layer,
    /// Where a screen reader and the Tab key come to it.
    reading: isize,
    mask: ContentMask<Pixels>,
    element: AnyElement,
}

impl<H: ImageCore> Element for GridElement<H> {
    type RequestLayoutState = ();
    type PrepaintState = Built;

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
        style.size.width = gpui::relative(1.).into();
        style.size.height = gpui::relative(1.).into();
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
    ) -> Built {
        let drawn = self.grid.update(cx, |grid, cx| grid.draw(bounds.size, window, cx));
        let definite = |of: gpui::Size<Pixels>| of.map(AvailableSpace::Definite);
        let rows = Bounds::from_corners(
            point(bounds.origin.x, bounds.origin.y + drawn.rows_top),
            bounds.bottom_right(),
        );
        // A screen reader reads the elements in the order they are prepainted,
        // so the heading comes first, and a press goes to the last one
        // prepainted under the pointer.
        let mut heading = drawn.heading;
        if let Some(heading) = &mut heading {
            let room = definite(size(bounds.size.width, drawn.rows_top));
            heading.prepaint_as_root(bounds.origin, room, window, cx);
        }
        let mut listening = self.grid.update(cx, |grid, cx| grid.listening(cx));
        listening.prepaint_as_root(rows.origin, definite(rows.size), window, cx);
        let grid = self.grid.read(cx);
        // The grid's places count from the side where a row starts, which stays where it is
        // as the side pane takes the other side and gives it back.
        let direction = TextDirection::translated(grid.look.strings.read(cx));
        let placed_at = |part: Bounds<Pixels>| {
            let left =
                rows.left() + direction.left_edge(part.origin.x, part.size.width, rows.size.width);
            Bounds::new(point(left, rows.origin.y + part.origin.y), part.size)
        };
        let uncovered = grid.uncovered(cx);
        let width = rows.size.width + uncovered;
        let left = rows.left() + direction.left_edge(px(0.), width, rows.size.width);
        let view = |top: Pixels| {
            Bounds::from_corners(point(left, top), point(left + width, rows.bottom()))
        };
        // The rows reach over the heading above by an open card's ring, and
        // stop under the pinned strip.
        let top = drawn.pinned_foot.map_or(rows.origin.y - RING_REACH, |foot| rows.origin.y + foot);
        let mut built: Vec<_> = (0..)
            .zip(drawn.elements)
            .map(|(reading, placed)| {
                let mut cut = view(if placed.under_pinned { top } else { rows.origin.y });
                if let Some(clip) = placed.clip {
                    cut = cut.intersect(&placed_at(clip));
                }
                let mask = ContentMask { bounds: cut };
                let mut element = placed.element;
                let available = size(
                    AvailableSpace::Definite(placed.bounds.size.width),
                    AvailableSpace::Definite(placed.bounds.size.height),
                );
                window.with_content_mask(Some(mask), |window| {
                    element.prepaint_as_root(
                        placed_at(placed.bounds).origin,
                        available,
                        window,
                        cx,
                    );
                });
                BuiltElement { layer: placed.layer, reading, mask, element }
            })
            .collect();
        // The sort is stable: a layer paints in the reading order.
        built.sort_by_key(|built| built.layer);
        self.grid.update(cx, |grid, cx| grid.built(cx));
        Built { listening, heading, rows: built }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        built: &mut Built,
        window: &mut Window,
        cx: &mut App,
    ) {
        built.listening.paint(window, cx);
        // Tab reaches controls in the order they paint, unless tab groups say
        // another. The heading comes first, and the grid's own group keeps its
        // place in the window's order.
        if let Some(heading) = &mut built.heading {
            heading.paint(window, cx);
        }
        window.with_tab_group(Some(0), |window| {
            for built in &mut built.rows {
                window.with_tab_group(Some(built.reading), |window| {
                    window.with_content_mask(Some(built.mask), |window| {
                        built.element.paint(window, cx)
                    });
                });
            }
        });
    }
}
