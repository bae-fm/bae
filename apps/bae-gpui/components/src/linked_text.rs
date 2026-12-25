//! A text with links over some of its words.

use std::{ops::Range, rc::Rc};

use bae_gpui_bae_kit::theme::GpuiTheme;
use bae_gpui_bae_kit_views::{shot_elements::shown_painted_text, WindowAction};
use gpui::{
    div, px, AnyElement, App, Bounds, Element, ElementId, GlobalElementId, HighlightStyle,
    InspectorElementId, InteractiveElement, IntoElement, LayoutId, ParentElement, Pixels,
    RenderOnce, Rgba, SharedString, StatefulInteractiveElement, Styled, StyledText, UnderlineStyle,
    Window,
};

use crate::LinkControl;

/// Says that the pointer came over the link at a place in its text, or left it.
pub type HoverLink = Rc<dyn Fn(usize, bool, &mut App)>;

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
/// it. The link at `hovered` underlines, and `hover` hears of the pointer.
#[derive(IntoElement)]
pub struct LinkedText {
    pub text: SharedString,
    pub links: Vec<TextLink>,
    pub hovered: Option<usize>,
    pub hover: HoverLink,
    pub theme: GpuiTheme,
}

impl RenderOnce for LinkedText {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let highlights = self.links.iter().enumerate().map(|(place, link)| {
            let underline = (self.hovered == Some(place))
                .then(|| UnderlineStyle { thickness: px(1.), ..Default::default() });
            let style = HighlightStyle {
                color: link.color.map(Into::into),
                underline,
                ..Default::default()
            };
            (link.range.clone(), style)
        });
        let styled = StyledText::new(self.text.clone()).with_highlights(highlights);
        let words = self.text.clone();
        let linked = Linked {
            styled,
            text: self.text,
            links: self.links,
            theme: self.theme,
            hover: self.hover,
        };
        shown_painted_text(linked, words, cx)
    }
}

/// The painted words of a [`LinkedText`], with its links' controls over them.
struct Linked {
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
        let mut controls = Vec::new();
        for (place, link) in self.links.iter().enumerate() {
            let name: SharedString = self.text[link.range.clone()].to_owned().into();
            // A link that wraps, or whose words run in both directions, has several boxes.
            let boxes = layout.range_bounds(link.range.clone());
            for (part, at) in boxes.into_iter().enumerate() {
                let open = link.open.clone();
                let id = match part {
                    0 => link.id.clone(),
                    _ => ElementId::from((link.id.clone(), format!("part-{part}"))),
                };
                let hover = self.hover.clone();
                let watched = ElementId::from((id.clone(), "hover"));
                let selector = id.to_string();
                let area = div().size_full().debug_selector(|| selector).cursor_pointer().child(
                    div()
                        .id(watched)
                        .size_full()
                        .on_hover(move |over, _, cx| hover(place, *over, cx)),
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
