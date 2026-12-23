use bae_gpui_bae_kit_views::shot_elements::shot_text;
use gpui::{
    div, AnyElement, App, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, ParentElement, Pixels, SharedString, Styled, TextAlign, TextStyle, Window,
};

/// Wrapping text no wider than `max_width`, at the narrowest width that keeps
/// its number of lines, so the lines come out near equal.
pub struct GpuiBalancedText {
    pub text: SharedString,
    pub max_width: Pixels,
}

impl Element for GpuiBalancedText {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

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
    ) -> (LayoutId, AnyElement) {
        let style = window.text_style();
        let width = balanced_width(&self.text, &style, self.max_width, window);
        let mut child = div()
            .w(width)
            .max_w_full()
            .text_align(TextAlign::Center)
            .child(shot_text(self.text.clone(), cx))
            .into_any_element();
        let layout = child.request_layout(window, cx);
        (layout, child)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: gpui::Bounds<Pixels>,
        child: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: gpui::Bounds<Pixels>,
        child: &mut AnyElement,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        child.paint(window, cx);
    }
}

/// The narrowest width, within half a point, at which the text wraps into as
/// many lines as at `max_width`; text of one line takes its own width.
fn balanced_width(
    text: &SharedString,
    style: &TextStyle,
    max_width: Pixels,
    window: &mut Window,
) -> Pixels {
    let font_size = style.font_size.to_pixels(window.rem_size());
    let run = style.to_run(text.len());
    let measure = |width: Pixels, window: &mut Window| {
        let lines = window
            .text_system()
            .shape_text(text.clone(), font_size, std::slice::from_ref(&run), Some(width), None)
            .expect("shaping the text succeeds");
        let count: usize = lines.iter().map(|line| line.wrap_boundaries().len() + 1).sum();
        let widest = lines.iter().map(|line| line.width()).fold(Pixels::ZERO, Pixels::max);
        (count, widest)
    };
    let (lines, widest) = measure(max_width, window);
    if lines == 1 {
        return widest.ceil();
    }
    let mut narrow = Pixels::ZERO;
    let mut wide = max_width;
    while wide - narrow > gpui::px(0.5) {
        let middle = (narrow + wide) / 2.;
        if measure(middle, window).0 > lines {
            narrow = middle;
        } else {
            wide = middle;
        }
    }
    wide
}
