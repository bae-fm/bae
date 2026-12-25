//! Paint observations for offscreen shots, and the node each text has in the accessibility tree.
//!
//! A text drawn with [`shot_text`] or [`shot_painted_text`] is recorded by a shot and read by a
//! screen reader. A node that has a name or a value and is a control or a single item, such as a
//! button or a heading, speaks for the texts inside it, which then get no node of their own.

use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::text_direction::TextDirection;
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, Bounds, Div, Element, ElementId, FocusHandle,
    Global, GlobalElementId, InspectorElementId, InteractiveElement, IntoElement, LayoutId,
    ParentElement, Pixels, SharedString, Stateful, StatefulInteractiveElement, TextStyle, Window,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Text,
    Button,
    Toggle,
    Radio,
    Field,
    Popup,
    Tab,
    Link,
    Image,
    Slider,
    Progress,
    Stepper,
    Other,
}

pub struct Semantics {
    pub role: Role,
    pub native: &'static str,
    pub label: Option<String>,
    pub value: Option<String>,
    pub placeholder: Option<String>,
    pub enabled: bool,
    pub selected: Option<bool>,
    pub focused: Option<bool>,
    pub selection: Option<String>,
    pub text: Option<TextStyle>,
}

impl Semantics {
    pub fn new(role: Role, native: &'static str) -> Self {
        Self {
            role,
            native,
            label: None,
            value: None,
            placeholder: None,
            enabled: true,
            selected: None,
            focused: None,
            selection: None,
            text: None,
        }
    }
}

pub struct PaintedElement {
    pub semantics: Semantics,
    pub bounds: Bounds<Pixels>,
    pub parent: Option<usize>,
}

pub enum Paint {
    Frame,
    Element(PaintedElement),
    ScrollClip(Bounds<Pixels>),
    Slot(Bounds<Pixels>),
}

type ObservePaint = dyn FnMut(Paint) -> Option<usize>;

pub struct ShotPaint {
    observe: Rc<RefCell<ObservePaint>>,
    parent: Option<usize>,
    /// Whether what paints now is inside a selected element.
    selected: bool,
    /// Whether what paints now is inside a window's frame.
    framed: bool,
}

impl Global for ShotPaint {}

impl ShotPaint {
    pub fn new(observe: impl FnMut(Paint) -> Option<usize> + 'static) -> Self {
        let observe = Rc::new(RefCell::new(observe));
        Self { observe, parent: None, selected: false, framed: false }
    }
}

/// Observes an element's own geometry without creating a layout or hitbox.
pub fn observed(element: impl IntoElement, semantics: Semantics, cx: &App) -> AnyElement {
    observe(element, Observation::Element(semantics), cx)
}

pub fn labelled_image(
    id: impl Into<ElementId>,
    label: SharedString,
    graphic: impl IntoElement,
    cx: &App,
) -> AnyElement {
    described_image(id, label, None, graphic, cx)
}

/// A [`labelled_image`] whose help tag says more than its label, which a screen reader reads as
/// its description.
pub(crate) fn described_image(
    id: impl Into<ElementId>,
    label: SharedString,
    description: Option<SharedString>,
    graphic: impl IntoElement,
    cx: &App,
) -> AnyElement {
    let mut semantics = Semantics::new(Role::Image, "Image");
    semantics.label = Some(label.to_string());
    let image = div()
        .id(id)
        .role(gpui::Role::Image)
        .aria_label(label)
        .when_some(description, |image, description| image.aria_description(description))
        .child(graphic);
    observed(image, semantics, cx)
}

/// A div that paints `text` and that a screen reader reads as `text`.
pub fn labelled_text(
    id: impl Into<ElementId>,
    text: SharedString,
    view: Div,
    cx: &App,
) -> Stateful<Div> {
    view.id(id).role(gpui::Role::Label).aria_value(text.clone()).child(shot_text(text, cx))
}

/// `text`, which a shot records and a screen reader reads.
pub fn shot_text(text: impl Into<SharedString>, cx: &App) -> AnyElement {
    let text = text.into();
    shot_painted_text(text.clone(), text, cx)
}

/// `element`, which paints `text` itself: a shot records those words and a screen reader reads
/// them.
pub fn shot_painted_text(element: impl IntoElement, text: SharedString, cx: &App) -> AnyElement {
    let spoken = SpokenText { element: element.into_any_element(), words: text.clone() };
    observe(spoken, Observation::Text(text), cx)
}

/// A mark that is made of a character, such as the dot between two facts: a shot records it and a
/// screen reader skips it.
pub fn shot_mark(mark: impl Into<SharedString>, cx: &App) -> AnyElement {
    unspoken(shot_text(mark, cx))
}

/// `element`, whose texts a screen reader skips, for words that it hears elsewhere, such as a row's
/// words that the row's name lists or a copy of a heading that a list holds at its top. The named
/// nodes inside `element` stay.
pub fn unspoken(element: impl IntoElement) -> AnyElement {
    Unspoken(element.into_any_element()).into_any()
}

pub fn shot_button(
    element: impl IntoElement,
    semantics: Semantics,
    focus: &FocusHandle,
    cx: &App,
) -> AnyElement {
    if cx.has_global::<ShotPaint>() {
        return observe(element, Observation::Button { semantics, focus: focus.clone() }, cx);
    }
    element.into_any_element()
}

/// Records each element painted inside `element` as selected, as a screen reader
/// reads the words of a picked row.
pub fn shot_selected(element: impl IntoElement, cx: &App) -> AnyElement {
    observe(element, Observation::Selected, cx)
}

/// Records the box of `element`, the stand-in a preview paints for content that
/// its component does not paint.
pub fn shot_slot(element: impl IntoElement, cx: &App) -> AnyElement {
    observe(element, Observation::Slot, cx)
}

/// Marks the start of a paint of the captured window.
pub fn shot_root(element: impl IntoElement, cx: &App) -> AnyElement {
    observe(element, Observation::Frame, cx)
}

fn observe(element: impl IntoElement, observation: Observation, cx: &App) -> AnyElement {
    let element = element.into_any_element();
    if cx.has_global::<ShotPaint>() {
        Observed { element, observation: Some(observation) }.into_any()
    } else {
        element
    }
}

/// Records the final bounds of a scroll viewport in the window.
pub fn scroll_clip(bounds: Bounds<Pixels>, window: &Window, cx: &App) {
    if let Some(recorder) = cx.try_global::<ShotPaint>() {
        let bounds = bounds.intersect(&window.content_mask().bounds);
        if !bounds.is_empty() {
            (recorder.observe.borrow_mut())(Paint::ScrollClip(bounds));
        }
    }
}

/// Records a custom element and gives its painted children the same parent.
pub fn paint_element(
    semantics: Semantics,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
    paint: impl FnOnce(&mut Window, &mut App),
) {
    let bounds = window.pixel_snap_bounds(bounds).intersect(&window.content_mask().bounds);
    if bounds.is_empty() || !cx.has_global::<ShotPaint>() {
        paint(window, cx);
        return;
    }

    let recorder = cx.global::<ShotPaint>();
    let parent = recorder.parent;
    let mut semantics = semantics;
    if recorder.selected {
        semantics.selected = Some(true);
    }
    let index = (recorder.observe.borrow_mut())(Paint::Element(PaintedElement {
        semantics,
        bounds,
        parent,
    }));
    cx.global_mut::<ShotPaint>().parent = index;
    paint(window, cx);
    cx.global_mut::<ShotPaint>().parent = parent;
}

enum Observation {
    Element(Semantics),
    Text(SharedString),
    Button { semantics: Semantics, focus: FocusHandle },
    Selected,
    Slot,
    Frame,
}

struct Observed {
    element: AnyElement,
    observation: Option<Observation>,
}

impl Element for Observed {
    type RequestLayoutState = ();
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
    ) -> (LayoutId, ()) {
        (self.element.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.element.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        match self.observation.take().expect("one paint per freshly rendered element") {
            Observation::Element(semantics) => {
                paint_element(semantics, bounds, window, cx, |window, cx| {
                    self.element.paint(window, cx);
                });
            }
            Observation::Text(text) => {
                let mut semantics = Semantics::new(Role::Text, "Text");
                semantics.label = Some(text.to_string());
                semantics.text = Some(window.text_style());
                paint_element(semantics, bounds, window, cx, |window, cx| {
                    self.element.paint(window, cx);
                });
            }
            Observation::Button { mut semantics, focus } => {
                semantics.focused = Some(semantics.enabled && focus.is_focused(window));
                paint_element(semantics, bounds, window, cx, |window, cx| {
                    self.element.paint(window, cx);
                });
            }
            Observation::Selected => {
                let before = std::mem::replace(&mut cx.global_mut::<ShotPaint>().selected, true);
                self.element.paint(window, cx);
                cx.global_mut::<ShotPaint>().selected = before;
            }
            Observation::Slot => {
                let bounds = window.pixel_snap_bounds(bounds);
                // The box is not cut at the window's edge: the board's box of a
                // stand-in that runs past the frame is not cut either.
                if bounds.intersects(&window.content_mask().bounds) {
                    (cx.global::<ShotPaint>().observe.borrow_mut())(Paint::Slot(bounds));
                }
                self.element.paint(window, cx);
            }
            // A frame inside another is a second window's content, part of one picture.
            Observation::Frame => {
                let recorder = cx.global::<ShotPaint>();
                let framed = recorder.framed;
                if !framed {
                    (recorder.observe.borrow_mut())(Paint::Frame);
                }
                cx.global_mut::<ShotPaint>().framed = true;
                self.element.paint(window, cx);
                cx.global_mut::<ShotPaint>().framed = framed;
            }
        }
    }
}

/// An element that paints `words`, with their node in the accessibility tree.
struct SpokenText {
    element: AnyElement,
    words: SharedString,
}

impl Element for SpokenText {
    type RequestLayoutState = ();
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
    ) -> (LayoutId, ()) {
        (self.element.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if window.is_a11y_active() {
            window.a11y_text(TextDirection::without_isolates(&self.words).into(), bounds);
        }
        self.element.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.element.paint(window, cx);
    }
}

/// An element whose texts get no node in the accessibility tree.
struct Unspoken(AnyElement);

impl Element for Unspoken {
    type RequestLayoutState = ();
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
    ) -> (LayoutId, ()) {
        (self.0.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        window.a11y_without_text(|window| self.0.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.0.paint(window, cx);
    }
}
