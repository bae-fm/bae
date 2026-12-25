//! A text with links over some of its words.

use std::{ops::Range, rc::Rc};

use bae_gpui_bae_kit::{text_direction::TextDirection, theme::GpuiTheme};
use bae_gpui_bae_kit_views::{
    shot_elements::{shown_painted_text, unspoken},
    WindowAction,
};
use gpui::{
    div, px, AnyElement, App, Bounds, Element, ElementId, GlobalElementId, HighlightStyle,
    InspectorElementId, InteractiveElement, IntoElement, LayoutId, ParentElement, Pixels,
    RenderOnce, Rgba, Role, SharedString, StatefulInteractiveElement, Styled, StyledText,
    TextLayout, UnderlineStyle, Window,
};

use crate::LinkControl;

/// Says that the pointer came over a box of a link, or left it.
pub type HoverLink = Rc<dyn Fn(LinkBox, bool, &mut App)>;

/// One box of a link's words, which has several when the link wraps. The pointer can reach a box
/// before it leaves the one next to it, so each is its own.
#[derive(Clone, Copy, PartialEq)]
pub struct LinkBox {
    /// The place of the link in its text.
    pub link: usize,
    /// The place of the box among the link's.
    pub part: usize,
}

/// A link over some words of a [`LinkedText`].
pub struct TextLink {
    /// The bytes of the text that are the link's words, which name it.
    pub range: Range<usize>,
    /// The id of the control over the link's first box.
    pub id: ElementId,
    /// The color of the link's words, when it is not that of the text around them.
    pub color: Option<Rgba>,
    pub open: WindowAction,
}

/// A text with a control over the words of each link: a reader hears it as a link and Tab reaches
/// it. The link with the box `hovered` underlines, and `hover` hears of the pointer.
///
/// A link whose first letter a cut at the text's end leaves out has no control. A screen reader
/// reads the words between the links, with the names past the cut among them.
#[derive(IntoElement)]
pub struct LinkedText {
    /// Tells the text's words from the page's other elements.
    pub id: ElementId,
    pub text: SharedString,
    /// The links, in the order of their words.
    pub links: Vec<TextLink>,
    pub hovered: Option<LinkBox>,
    pub hover: HoverLink,
    pub theme: GpuiTheme,
}

impl RenderOnce for LinkedText {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let highlights = self.links.iter().enumerate().map(|(place, link)| {
            let underline = self
                .hovered
                .is_some_and(|hovered| hovered.link == place)
                .then(|| UnderlineStyle { thickness: px(1.), ..Default::default() });
            let style = HighlightStyle {
                color: link.color.map(Into::into),
                underline,
                ..Default::default()
            };
            (link.range.clone(), style)
        });
        let styled = StyledText::new(self.text.clone()).with_highlights(highlights);
        let words = SharedString::from(TextDirection::without_isolates(&self.text));
        let linked = Linked {
            id: self.id,
            styled,
            text: self.text,
            links: self.links,
            theme: self.theme,
            hover: self.hover,
        };
        // A screen reader reads the links and the words between them one by one.
        unspoken(shown_painted_text(linked, words, cx))
    }
}

/// The painted words of a [`LinkedText`], with its links' controls over them.
struct Linked {
    id: ElementId,
    styled: StyledText,
    text: SharedString,
    links: Vec<TextLink>,
    theme: GpuiTheme,
    hover: HoverLink,
}

impl Element for Linked {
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
        // GPUI ends a text that it cuts with an ellipsis.
        let shown = layout.text();
        let cut = (shown != self.text.as_ref())
            .then(|| shown.strip_suffix('…').expect("a cut text ends with an ellipsis").len());
        let end = cut.unwrap_or(self.text.len());
        // The words and the links' controls, in reading order.
        let mut parts = Vec::new();
        let mut words_start = 0;
        for (place, link) in self.links.iter().enumerate() {
            if link.range.start >= end {
                break;
            }
            let words = words_start..link.range.start;
            parts.extend(self.words(place, words, end, &layout, window, cx));
            // A link cut in its middle has the ellipsis too.
            let painted = match cut {
                Some(cut) if link.range.end > cut => link.range.start..shown.len(),
                _ => link.range.clone(),
            };
            self.controls(place, link, layout.range_bounds(painted), &mut parts, window, cx);
            words_start = link.range.end;
        }
        let rest = words_start..self.text.len();
        parts.extend(self.words(self.links.len(), rest, end, &layout, window, cx));
        parts
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        parts: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.styled.paint(None, inspector_id, bounds, state, &mut (), window, cx);
        for part in parts {
            part.paint(window, cx);
        }
    }
}

impl Linked {
    /// What a screen reader reads of the words of `stretch`, which no link covers: a node over the
    /// letters that show before `end`, or over the text when none of them do. `place` is that of
    /// the link after them.
    fn words(
        &self,
        place: usize,
        stretch: Range<usize>,
        end: usize,
        layout: &TextLayout,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let words = TextDirection::without_isolates(&self.text[stretch.clone()]);
        if words.is_empty() {
            return None;
        }
        let shown = stretch.start..stretch.end.min(end);
        let boxes = if shown.is_empty() { Vec::new() } else { layout.range_bounds(shown) };
        let at = boxes.into_iter().reduce(|all, next| all.union(&next));
        let at = at.unwrap_or_else(|| layout.bounds());
        let mut node = div()
            .id(ElementId::from((self.id.clone(), format!("words-{place}"))))
            .size_full()
            .role(Role::Label)
            .aria_value(SharedString::from(words))
            .into_any_element();
        node.prepaint_as_root(at.origin, at.size.into(), window, cx);
        Some(node)
    }

    /// Adds to `parts` the controls of `link`, the one at `place`, over `boxes`: one for each
    /// box, as a link that wraps, or whose words run in both directions, has several.
    fn controls(
        &self,
        place: usize,
        link: &TextLink,
        boxes: Vec<Bounds<Pixels>>,
        parts: &mut Vec<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let name: SharedString = self.text[link.range.clone()].to_owned().into();
        for (part, at) in boxes.into_iter().enumerate() {
            let open = link.open.clone();
            let id = match part {
                0 => link.id.clone(),
                _ => ElementId::from((link.id.clone(), format!("part-{part}"))),
            };
            let hover = self.hover.clone();
            let watched = ElementId::from((id.clone(), "hover"));
            let selector = id.to_string();
            let under = LinkBox { link: place, part };
            let area = div().size_full().debug_selector(|| selector).cursor_pointer().child(
                div().id(watched).size_full().on_hover(move |over, _, cx| hover(under, *over, cx)),
            );
            // The first box has the link's first letter: it names the link and takes Tab; the
            // others only click.
            let mut control = if part == 0 {
                let control = LinkControl {
                    id,
                    name: name.clone(),
                    help: None,
                    view: area,
                    theme: self.theme,
                    open,
                };
                control.element(window, cx)
            } else {
                area.id(id).on_click(move |_, window, cx| open(window, cx)).into_any_element()
            };
            control.prepaint_as_root(at.origin, at.size.into(), window, cx);
            parts.push(control);
        }
    }
}

/// The link under the pointer, after the pointer came over `link` or left it.
pub fn link_under_pointer<Link: PartialEq>(
    current: Option<Link>,
    link: Link,
    over: bool,
) -> Option<Link> {
    match (over, current) {
        (true, _) => Some(link),
        (false, Some(current)) if current == link => None,
        (false, current) => current,
    }
}
