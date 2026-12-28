//! Text whose lines keep their last two words together.

use gpui::{
    div, size, AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, ParentElement, Pixels, SharedString, Style, Styled,
    TextStyle, Window,
};

use crate::{shaped_width, shot_elements::shown_text, wrapped_text};

/// Wrapping text, in the text style around it, that keeps the last two words of each of its lines
/// together where the two fit on one line.
pub struct GpuiKeptLineEndings {
    pub text: SharedString,
}

/// `text` with a no-break space between the last two words of each line, where the two fit in
/// `width`. GPUI breaks a pair wider than its line before whichever glyph overflows, the no-break
/// space included, so a pair that does not fit keeps its space.
fn keep_line_endings_together(
    text: &str,
    width: Option<Pixels>,
    style: &TextStyle,
    window: &Window,
) -> SharedString {
    let size = style.font_size.to_pixels(window.rem_size());
    let lines = text.split('\n').map(|line| {
        let end = line.trim_end_matches([' ', '\t']).len();
        let Some(space) = line[..end].rfind(' ') else { return line.to_owned() };
        let head = &line[..space];
        let Some(before) = head.rsplit(char::is_whitespace).next().filter(|word| !word.is_empty())
        else {
            return line.to_owned();
        };
        let last = &line[space + 1..];
        let pair = format!("{before}\u{a0}{}", &line[space + 1..end]);
        if width.is_some_and(|width| shaped_width(pair.into(), style.font(), size, window) > width)
        {
            return line.to_owned();
        }
        format!("{head}\u{a0}{last}")
    });
    lines.collect::<Vec<_>>().join("\n").into()
}

impl Element for GpuiKeptLineEndings {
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
        // Layout measures after the parents' text styles have left the window.
        let style = window.text_style();
        let layout =
            window.request_measured_layout(Style::default(), move |known, available, window, _| {
                let offered = known.width.or(match available.width {
                    AvailableSpace::Definite(width) => Some(width),
                    AvailableSpace::MinContent | AvailableSpace::MaxContent => None,
                });
                let kept = keep_line_endings_together(&text, offered, &style, window);
                let wrapped = wrapped_text(&kept, &style, offered, window);
                let width = known.width.unwrap_or_else(|| wrapped.longest.ceil());
                size(width, wrapped.line_height * wrapped.lines as f32)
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
        let kept = keep_line_endings_together(&self.text, Some(bounds.size.width), &style, window);
        let mut child = div().w(bounds.size.width).child(shown_text(kept, cx)).into_any_element();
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
