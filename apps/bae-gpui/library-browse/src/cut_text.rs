use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::shot_elements::shot_text;
use bae_gpui_bae_kit_views::WindowAction;
use bae_gpui_components::GpuiActionText;
use gpui::{
    div, size, AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, ParentElement, Pixels, SharedString, Size, Style,
    Styled, TextStyle, Window,
};

/// Text cut at `lines` lines with *More* under it, which shows the rest. Text that fits shows
/// whole with no *More*, and so does `expanded` text.
pub(crate) struct GpuiCutText {
    pub(crate) text: SharedString,
    pub(crate) lines: usize,
    pub(crate) expanded: bool,
    pub(crate) more: ElementId,
    pub(crate) more_label: SharedString,
    pub(crate) expand: WindowAction,
    pub(crate) theme: GpuiTheme,
}

/// How many lines the text takes at a width, and the height of one.
fn measure(
    text: &SharedString,
    style: &TextStyle,
    width: Pixels,
    window: &mut Window,
) -> (usize, Pixels) {
    let font_size = style.font_size.to_pixels(window.rem_size());
    let line_height =
        window.pixel_snap(style.line_height.to_pixels(font_size.into(), window.rem_size()));
    let run = style.to_run(text.len());
    let lines = window
        .text_system()
        .shape_text(text.clone(), font_size, std::slice::from_ref(&run), Some(width), None)
        .expect("shaping the text succeeds");
    let count = lines.iter().map(|line| line.wrap_boundaries().len() + 1).sum();
    (count, line_height)
}

impl Element for GpuiCutText {
    type RequestLayoutState = TextStyle;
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
        _: &mut App,
    ) -> (LayoutId, TextStyle) {
        // Layout measures after the parents' text styles have left the window.
        let style = window.text_style();
        let (text, measured, lines, expanded) =
            (self.text.clone(), style.clone(), self.lines, self.expanded);
        let layout =
            window.request_measured_layout(Style::default(), move |known, available, window, _| {
                let width = known.width.or(match available.width {
                    AvailableSpace::Definite(width) => Some(width),
                    AvailableSpace::MinContent | AvailableSpace::MaxContent => None,
                });
                let width = width.unwrap_or(Pixels::MAX);
                let (count, line_height) = measure(&text, &measured, width, window);
                let height = if expanded || count <= lines {
                    line_height * count as f32
                } else {
                    // The cut lines, the gap and the line of *More*.
                    line_height * (lines + 1) as f32 + ThemeSpace::INLINE
                };
                Size { width, height }
            });
        (layout, style)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        style: &mut TextStyle,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let (count, line_height) = measure(&self.text, style, bounds.size.width, window);
        let cut = !self.expanded && count > self.lines;
        let lines = self.lines;
        let color = self.theme.color(GpuiThemeColor::TEXT_SECONDARY);
        let text =
            div().w(bounds.size.width).text_color(color).child(shot_text(self.text.clone(), cx));
        let text = if cut { text.line_clamp(lines).text_ellipsis() } else { text };
        let mut children = vec![(text.into_any_element(), bounds.origin)];
        if cut {
            let more = GpuiActionText {
                id: self.more.clone(),
                text: self.more_label.clone(),
                theme: self.theme,
                act: self.expand.clone(),
            };
            let mut origin = bounds.origin;
            origin.y += line_height * lines as f32 + ThemeSpace::INLINE;
            let more = GpuiThemeTextStyle::BODY.styled_div(true).child(more);
            children.push((more.into_any_element(), origin));
        }
        children
            .into_iter()
            .map(|(mut child, origin)| {
                let space =
                    size(AvailableSpace::Definite(bounds.size.width), AvailableSpace::MinContent);
                child.prepaint_as_root(origin, space, window, cx);
                child
            })
            .collect()
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut TextStyle,
        children: &mut Vec<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        for child in children {
            child.paint(window, cx);
        }
    }
}
