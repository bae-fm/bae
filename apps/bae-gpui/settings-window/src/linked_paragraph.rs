//! A paragraph whose links are words inside it.

use std::{ops::Range, rc::Rc};

use bae_gpui_bae_kit::theme::GpuiTheme;
use bae_gpui_bae_kit_views::shot_elements::shot_painted_text;
use bae_gpui_components::LinkControl;
use gpui::{
    div, point, px, size, AnyElement, App, Bounds, Element, ElementId, GlobalElementId,
    HighlightStyle, InspectorElementId, InteractiveElement, IntoElement, LayoutId, ParentElement,
    Pixels, Role, SharedString, StatefulInteractiveElement, Styled, StyledText, TextLayout,
    UnderlineStyle, Window,
};
use url::Url;

/// Opens the page a link names.
pub(crate) type OpenLink = Rc<dyn Fn(Url, &mut Window, &mut App)>;

/// Says that the pointer came over the link at a place in its paragraph, or left it.
pub(crate) type HoverLink = Rc<dyn Fn(usize, bool, &mut App)>;

/// A paragraph read from a catalog string whose links are written `[words](address)`. Each link
/// draws in the accent color and underlines under the pointer, a reader hears it as a link and Tab
/// reaches it.
pub(crate) struct LinkedParagraph {
    text: SharedString,
    links: Vec<(Range<usize>, Url)>,
}

impl LinkedParagraph {
    pub(crate) fn new(markdown: &str) -> Self {
        let mut text = String::new();
        let mut links = Vec::new();
        let mut rest = markdown;
        while let Some((before, words, address, after)) = next_link(rest) {
            text.push_str(before);
            let start = text.len();
            text.push_str(words);
            let url = Url::parse(address).expect("the catalog's links are web addresses");
            links.push((start..text.len(), url));
            rest = after;
        }
        text.push_str(rest);
        Self { text: text.into(), links }
    }

    /// The paragraph named `id`, whose links `open` opens. The link at `hovered` underlines, and
    /// `hover` hears of the pointer.
    pub(crate) fn element(
        self,
        id: &'static str,
        theme: GpuiTheme,
        hovered: Option<usize>,
        hover: HoverLink,
        open: OpenLink,
        cx: &App,
    ) -> AnyElement {
        let highlights = self.links.iter().enumerate().map(|(link, (range, _))| {
            let underline = (hovered == Some(link))
                .then(|| UnderlineStyle { thickness: px(1.), ..Default::default() });
            let style = HighlightStyle {
                color: Some(theme.accent().into()),
                underline,
                ..Default::default()
            };
            (range.clone(), style)
        });
        let styled = StyledText::new(self.text.clone()).with_highlights(highlights);
        let text = self.text.clone();
        let links =
            LinkedText { id, styled, text: self.text, links: self.links, theme, hover, open };
        div()
            .id(id)
            .role(Role::Label)
            .aria_value(text.clone())
            .child(shot_painted_text(links, text, cx))
            .into_any_element()
    }
}

/// The first link in `markdown`: what comes before it, its words, its address and what follows.
fn next_link(markdown: &str) -> Option<(&str, &str, &str, &str)> {
    let open = markdown.find('[')?;
    let (before, from_open) = markdown.split_at(open);
    let (words, from_words) = from_open[1..].split_once("](")?;
    let (address, after) = from_words.split_once(')')?;
    Some((before, words, address, after))
}

/// The text of a paragraph, with a link control over the words of each link.
struct LinkedText {
    id: &'static str,
    styled: StyledText,
    text: SharedString,
    links: Vec<(Range<usize>, Url)>,
    theme: GpuiTheme,
    hover: HoverLink,
    open: OpenLink,
}

impl Element for LinkedText {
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
        _id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.styled.request_layout(None, inspector_id, window, cx)
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.styled.prepaint(None, inspector_id, bounds, state, window, cx);
        let layout = self.styled.layout().clone();
        let mut controls = Vec::new();
        for (link, (range, url)) in self.links.iter().enumerate() {
            let name: SharedString = self.text[range.clone()].to_owned().into();
            for (row, place) in rows_of(&layout, &self.text, range).into_iter().enumerate() {
                let (open, url) = (self.open.clone(), url.clone());
                let id = ElementId::from((ElementId::from(self.id), format!("link-{link}-{row}")));
                let hover = self.hover.clone();
                let watched = ElementId::from((id.clone(), "hover"));
                let area = div().size_full().cursor_pointer().child(
                    div()
                        .id(watched)
                        .size_full()
                        .on_hover(move |over, _, cx| hover(link, *over, cx)),
                );
                // The first row of a wrapped link names it and takes Tab; the others only click.
                let mut control = if row == 0 {
                    let control = LinkControl {
                        id,
                        name: name.clone(),
                        help: None,
                        view: area,
                        theme: self.theme,
                        open: Rc::new(move |window, cx| open(url.clone(), window, cx)),
                    };
                    control.element(window, cx)
                } else {
                    area.id(id)
                        .on_click(move |_, window, cx| open(url.clone(), window, cx))
                        .into_any_element()
                };
                control.prepaint_as_root(place.origin, place.size.into(), window, cx);
                controls.push(control);
            }
        }
        controls
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        controls: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.styled.paint(None, inspector_id, bounds, state, &mut (), window, cx);
        for control in controls {
            control.paint(window, cx);
        }
    }
}

/// Where the laid-out words of `range` are, one box for each row they are on.
fn rows_of(layout: &TextLayout, text: &str, range: &Range<usize>) -> Vec<Bounds<Pixels>> {
    let place = |index| layout.position_for_index(index).expect("the index is inside the text");
    let mut rows: Vec<Bounds<Pixels>> = Vec::new();
    let mut start = range.start;
    for (offset, letter) in text[range.clone()].char_indices() {
        let end = range.start + offset + letter.len_utf8();
        let (mut from, to) = (place(start), place(end));
        start = end;
        // The place of the index where a row wraps is the end of the row before, so the letter
        // that starts a row runs from the row's left edge.
        if from.y != to.y {
            from = point(layout.bounds().left(), to.y);
        }
        let (left, right) = (from.x.min(to.x), from.x.max(to.x));
        match rows.last_mut().filter(|row| row.origin.y == from.y) {
            Some(row) => {
                let right = right.max(row.right());
                row.origin.x = row.origin.x.min(left);
                row.size.width = right - row.origin.x;
            }
            None => rows
                .push(Bounds::new(point(left, from.y), size(right - left, layout.line_height()))),
        }
    }
    rows
}
