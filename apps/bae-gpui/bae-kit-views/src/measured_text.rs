//! Wrapping text whose size and words depend on the width it gets.

use gpui::{
    div, AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, ParentElement, Pixels, SharedString, Size, Style,
    Styled, TextStyle, Window,
};

use crate::shot_elements::shown_text;

/// How a [`GpuiMeasuredText`] fits its text to the width it gets.
pub trait TextFit: Clone + 'static {
    /// The size the text takes where its parent offers the width `offered`, or none where the
    /// parent asks for the text's own width.
    fn size(&self, offered: Option<Pixels>, style: &TextStyle, window: &mut Window)
        -> Size<Pixels>;

    /// The words drawn in a box `width` wide.
    fn words(&self, width: Pixels, style: &TextStyle, window: &mut Window) -> SharedString;
}

/// Text in the text style around it, which its [`TextFit`] sizes and words once layout knows the
/// width.
pub struct GpuiMeasuredText<F>(pub F);

impl<F: TextFit> Element for GpuiMeasuredText<F> {
    type RequestLayoutState = ();
    type PrepaintState = AnyElement;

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
        _: &mut App,
    ) -> (LayoutId, ()) {
        let fit = self.0.clone();
        // Layout measures after the parents' text styles have left the window.
        let style = window.text_style();
        let layout =
            window.request_measured_layout(Style::default(), move |known, available, window, _| {
                let offered = known.width.or(match available.width {
                    AvailableSpace::Definite(width) => Some(width),
                    AvailableSpace::MinContent | AvailableSpace::MaxContent => None,
                });
                let fitted = fit.size(offered, &style, window);
                gpui::size(known.width.unwrap_or(fitted.width), fitted.height)
            });
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let style = window.text_style();
        let words = self.0.words(bounds.size.width, &style, window);
        let mut child = div().w(bounds.size.width).child(shown_text(words, cx)).into_any_element();
        let space = bounds.size.map(AvailableSpace::Definite);
        child.prepaint_as_root(bounds.origin, space, window, cx);
        child
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        child: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        child.paint(window, cx);
    }
}
