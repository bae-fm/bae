use bae_gpui_bae_kit_views::{shot_elements::shown_text, wrapped_text, WrappedText};
use gpui::{
    div, size, AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, ParentElement, Pixels, SharedString, Size, Style,
    Styled, TextStyle, Window,
};

/// Wrapping text no wider than `max_width` or the space its parent offers, at the narrowest
/// width that keeps its number of lines, so the lines come out near equal.
pub struct GpuiBalancedText {
    pub text: SharedString,
    pub max_width: Pixels,
}

impl Element for GpuiBalancedText {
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
        let text = self.text.clone();
        let max_width = self.max_width;
        // Layout measures after the parents' text styles have left the window.
        let style = window.text_style();
        let layout =
            window.request_measured_layout(Style::default(), move |known, available, window, _| {
                let offered = known.width.or(match available.width {
                    AvailableSpace::Definite(width) => Some(width),
                    AvailableSpace::MinContent | AvailableSpace::MaxContent => None,
                });
                let widest = offered.map_or(max_width, |width| width.min(max_width));
                let balanced = balanced_size(&text, &style, widest, window);
                size(known.width.unwrap_or(balanced.width), balanced.height)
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
        let mut child =
            div().w(bounds.size.width).child(shown_text(self.text.clone(), cx)).into_any_element();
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

/// The text's size at the narrowest width, within half a point, at which it wraps into as
/// many lines as at `widest`; text of one line takes its own width.
fn balanced_size(
    text: &SharedString,
    style: &TextStyle,
    widest: Pixels,
    window: &mut Window,
) -> Size<Pixels> {
    let WrappedText { lines, longest, line_height } =
        wrapped_text(text, style, Some(widest), window);
    let height = line_height * lines as f32;
    if lines == 1 {
        return size(longest, height);
    }
    let mut narrow = Pixels::ZERO;
    let mut wide = widest;
    while wide - narrow > gpui::px(0.5) {
        let middle = (narrow + wide) / 2.;
        if wrapped_text(text, style, Some(middle), window).lines > lines {
            narrow = middle;
        } else {
            wide = middle;
        }
    }
    size(wide, height)
}
