//! Where the card stands, and what counts as outside it: under the title bar, its trailing
//! edge on the search field's.

use std::{cell::Cell, rc::Rc};

use bae_gpui_bae_kit::theme::ThemeSpace;
use bae_gpui_bae_kit_views::AnchorBounds;
use bae_gpui_components::SearchFieldPlace;
use gpui::{
    point, size, AnyElement, App, AvailableSpace, Bounds, DispatchPhase, Element, ElementId,
    GlobalElementId, InspectorElementId, LayoutId, MouseDownEvent, Pixels, Point, Position,
    ScrollEvent, Style, Window,
};

use super::face;

/// A press or a turn of the wheel outside the card and the field.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Outside {
    Press,
    Wheel,
}

type Dismiss = Rc<dyn Fn(Outside, &mut Window, &mut App)>;

/// The card where the title bar last drew its search field, read as the card is placed, so
/// that it is where the field is drawn now.
pub(super) struct UnderSearchField {
    pub card: AnyElement,
    pub field: Rc<Cell<Option<SearchFieldPlace>>>,
    /// The menu bar's titles, which a press on leaves the card be.
    pub menu_titles: Vec<AnchorBounds>,
    pub outside: Dismiss,
}

impl Element for UnderSearchField {
    type RequestLayoutState = ();
    /// The card's bounds and the field's.
    type PrepaintState = [Bounds<Pixels>; 2];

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
        let style = Style { position: Position::Absolute, ..Style::default() };
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> [Bounds<Pixels>; 2] {
        // The title bar is drawn before the card, and a card shows only for its field.
        let field = self.field.get().expect("the title bar placed its search field");
        let room = size(AvailableSpace::Definite(face::WIDTH), AvailableSpace::MinContent);
        let card = self.card.layout_as_root(room, window, cx);
        let origin: Point<Pixels> = point(
            field.left_ending_with_field(window, face::WIDTH),
            field.bar_bottom + ThemeSpace::INLINE,
        );
        self.card.prepaint_at(origin, window, cx);
        let left = field.left_ending_with_field(window, field.width);
        let field = Bounds::new(point(left, field.top), size(field.width, field.height));
        [Bounds::new(origin, card), field]
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        inside: &mut [Bounds<Pixels>; 2],
        window: &mut Window,
        cx: &mut App,
    ) {
        self.card.paint(window, cx);
        // Heard before what is under the pointer, which gets the event too.
        let titles = self.menu_titles.iter().map(AnchorBounds::get);
        let regions: Vec<_> = inside.iter().copied().chain(titles).collect();
        let outside =
            move |position: &Point<Pixels>| !regions.iter().any(|region| region.contains(position));
        let dismiss = self.outside.clone();
        let pressed = outside.clone();
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture && pressed(&event.position) {
                dismiss(Outside::Press, window, cx);
            }
        });
        let dismiss = self.outside.clone();
        window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture && outside(&event.position) {
                dismiss(Outside::Wheel, window, cx);
            }
        });
    }
}
