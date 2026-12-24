//! The element that lays out the list of sections with the heading that stays over it.

use bae_gpui_bae_kit::theme::ThemeSpace;
use bae_gpui_bae_kit_services::ImageCore;
use gpui::{
    AnyElement, App, Bounds, ContentMask, Element, ElementId, Entity, GlobalElementId,
    InspectorElementId, LayoutId, Pixels, Point, Style, Window,
};

use super::{heading_height, GpuiCoverGallery};

/// The list of sections with the heading that stays over it, laid out at the width it is given.
pub(super) struct Sections<H> {
    gallery: Entity<GpuiCoverGallery<H>>,
}

impl<H> Sections<H> {
    /// The list of `gallery`'s sections.
    pub(super) fn new(gallery: Entity<GpuiCoverGallery<H>>) -> Self {
        Self { gallery }
    }
}

/// The list of sections, and the heading that stays over it with where the list shows below it.
pub(super) struct SectionsDrawn {
    list: AnyElement,
    stuck: Option<(Pixels, AnyElement)>,
}

impl<H: ImageCore> Element for Sections<H> {
    type RequestLayoutState = ();
    type PrepaintState = SectionsDrawn;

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
    ) -> SectionsDrawn {
        let mut list =
            self.gallery.update(cx, |gallery, cx| gallery.sections(bounds.size.width, window, cx));
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            list.prepaint_as_root(bounds.origin, bounds.size.into(), window, cx);
            let stuck = self.gallery.read(cx).stuck_heading(bounds, cx).map(|(at, mut heading)| {
                let width = gpui::AvailableSpace::Definite(bounds.size.width);
                let height = gpui::AvailableSpace::MinContent;
                heading.prepaint_as_root(at, gpui::size(width, height), window, cx);
                (at.y + heading_height() + ThemeSpace::HAIRLINE, heading)
            });
            SectionsDrawn { list, stuck }
        })
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        drawn: &mut SectionsDrawn,
        window: &mut Window,
        cx: &mut App,
    ) {
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            // The heading paints before the list, so that a screen's words read in order, and
            // the list paints below it, so that the pictures scroll under it.
            let mut below = bounds;
            if let Some((bottom, heading)) = &mut drawn.stuck {
                heading.paint(window, cx);
                below = Bounds::from_corners(
                    Point { x: bounds.left(), y: *bottom },
                    bounds.bottom_right(),
                );
            }
            window.with_content_mask(Some(ContentMask { bounds: below }), |window| {
                drawn.list.paint(window, cx);
            });
        });
    }
}
