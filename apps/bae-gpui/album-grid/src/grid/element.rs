//! The one element that draws the grid: it builds the elements of the rows
//! near its view and places them.

use bae_gpui_bae_kit_services::ImageCore;
use gpui::{
    point, size, AnyElement, App, AvailableSpace, Bounds, ContentMask, Element, ElementId, Entity,
    GlobalElementId, InspectorElementId, LayoutId, Pixels, Style, Window,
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

/// The built elements in the order they paint.
pub(super) struct Built(Vec<BuiltElement>);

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
        let right = bounds.right() + self.grid.read(cx).uncovered(cx);
        let view = |top: Pixels| {
            Bounds::from_corners(point(bounds.origin.x, top), point(right, bounds.bottom()))
        };
        // The rows reach over the heading above by an open card's ring, and
        // stop under the pinned strip.
        let top =
            drawn.pinned_foot.map_or(bounds.origin.y - RING_REACH, |foot| bounds.origin.y + foot);
        // A screen reader reads the elements in the order they are prepainted,
        // and a press goes to the last one prepainted under the pointer.
        let mut built: Vec<_> = (0..)
            .zip(drawn.elements)
            .map(|(reading, placed)| {
                let mut cut = view(if placed.under_pinned { top } else { bounds.origin.y });
                if let Some(clip) = placed.clip {
                    cut = cut.intersect(&Bounds::new(bounds.origin + clip.origin, clip.size));
                }
                let mask = ContentMask { bounds: cut };
                let mut element = placed.element;
                let available = size(
                    AvailableSpace::Definite(placed.bounds.size.width),
                    AvailableSpace::Definite(placed.bounds.size.height),
                );
                window.with_content_mask(Some(mask), |window| {
                    element.prepaint_as_root(
                        bounds.origin + placed.bounds.origin,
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
        Built(built)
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
        // Tab reaches controls in the order they paint, unless tab groups say
        // another. The grid's own group keeps its place in the window's order.
        window.with_tab_group(Some(0), |window| {
            for built in &mut built.0 {
                window.with_tab_group(Some(built.reading), |window| {
                    window.with_content_mask(Some(built.mask), |window| {
                        built.element.paint(window, cx)
                    });
                });
            }
        });
    }
}
