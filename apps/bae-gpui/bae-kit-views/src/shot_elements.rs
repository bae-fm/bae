//! Paint observations for offscreen shots.

use std::{cell::RefCell, rc::Rc};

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

pub fn shot_text(text: impl Into<SharedString>, cx: &App) -> AnyElement {
    let text = text.into();
    if cx.has_global::<ShotPaint>() {
        return observe(text.clone(), Observation::Text(text), cx);
    }
    text.into_any_element()
}

/// Records `text` for an element that paints those words itself.
pub fn shot_painted_text(element: impl IntoElement, text: SharedString, cx: &App) -> AnyElement {
    if cx.has_global::<ShotPaint>() {
        return observe(element, Observation::Text(text), cx);
    }
    element.into_any_element()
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
