//! The one element that draws the strip's row: it places the groups where the glide and the
//! scroll have them, which the strip's view never reads.

use bae_gpui_bae_kit::theme::{GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_services::ImageCore;
use bae_gpui_services::lightbox_place::LightboxImage;
use gpui::{
    point, relative, size, AnyElement, App, AvailableSpace, Bounds, Element, ElementId, Entity,
    GlobalElementId, InspectorElementId, LayoutId, Pixels, Style, Window,
};

use super::{Strip, THUMBNAIL};

pub(super) struct StripElement<Item: LightboxImage, H> {
    strip: Entity<Strip<Item, H>>,
}

impl<Item: LightboxImage, H> StripElement<Item, H> {
    pub(super) fn new(strip: Entity<Strip<Item, H>>) -> Self {
        Self { strip }
    }
}

/// A group's title over its pictures.
pub(super) fn height() -> Pixels {
    let title = GpuiThemeTextStyle::DETAIL.line_height.expect("detail line height");
    title + ThemeSpace::COMPACT + THUMBNAIL
}

impl<Item: LightboxImage + 'static, H: ImageCore> Element for StripElement<Item, H>
where
    Item::Id: 'static,
{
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
        style.size.height = height().into();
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
        let groups = self.strip.update(cx, |strip, cx| strip.place(bounds.size.width, window, cx));
        groups
            .into_iter()
            .map(|(left, width, mut group)| {
                let available = size(
                    AvailableSpace::Definite(width),
                    AvailableSpace::Definite(bounds.size.height),
                );
                let origin = bounds.origin + point(left, Pixels::ZERO);
                group.prepaint_as_root(origin, available, window, cx);
                group
            })
            .collect()
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        groups: &mut Vec<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        for group in groups {
            group.paint(window, cx);
        }
    }
}
