//! Paint observations for offscreen shots.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, Global, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, Pixels, TextStyle, Window,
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
    OpaqueOverlay(Bounds<Pixels>),
}

type ObservePaint = dyn FnMut(Paint) -> Option<usize>;

pub struct ShotPaint {
    observe: Rc<RefCell<ObservePaint>>,
    parent: Option<usize>,
}

impl Global for ShotPaint {}

impl ShotPaint {
    pub fn new(observe: impl FnMut(Paint) -> Option<usize> + 'static) -> Self {
        Self { observe: Rc::new(RefCell::new(observe)), parent: None }
    }
}

/// Observes an element's own geometry without creating a layout or hitbox.
pub fn observed(element: impl IntoElement, semantics: Semantics, cx: &App) -> AnyElement {
    observe(element, Observation::Element(semantics), cx)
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
    observe_region(bounds, window, cx, Paint::ScrollClip);
}

/// Call immediately before painting an opaque overlay's background.
pub fn opaque_overlay(bounds: Bounds<Pixels>, window: &Window, cx: &App) {
    observe_region(bounds, window, cx, Paint::OpaqueOverlay);
}

fn observe_region(
    bounds: Bounds<Pixels>,
    window: &Window,
    cx: &App,
    paint: impl FnOnce(Bounds<Pixels>) -> Paint,
) {
    if let Some(recorder) = cx.try_global::<ShotPaint>() {
        let bounds = bounds.intersect(&window.content_mask().bounds);
        if !bounds.is_empty() {
            (recorder.observe.borrow_mut())(paint(bounds));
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
            Observation::Frame => {
                let recorder = cx.global::<ShotPaint>();
                (recorder.observe.borrow_mut())(Paint::Frame);
                self.element.paint(window, cx);
            }
        }
    }
}
