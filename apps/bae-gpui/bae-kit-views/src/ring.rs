//! The ring around a focused control, or around a focused or refused field, and the thin edge
//! around a button with a control's fill.

use bae_gpui_bae_kit::theme::GpuiTheme;
use gpui::{
    accesskit::Node, px, quad, transparent_black, A11ySubtreeBuilder, App, BorderStyle, Bounds,
    Edges, Element, ElementId, FocusHandle, GlobalElementId, Hitbox, InspectorElementId,
    InteractiveElement, Interactivity, LayoutId, Pixels, Rgba, Role, Style, Visibility, Window,
};

/// The ring's width, which is also how far it reaches past the outline it follows.
const WIDTH: Pixels = px(3.);

/// The width of each line of a button's edge.
const EDGE: Pixels = px(0.5);

/// The color of the ring on a view that has focus.
pub fn focus_color(theme: GpuiTheme) -> Rgba {
    theme.accent().opacity(0.45)
}

/// When a view shows its ring, and in which color.
pub(crate) enum Ring {
    /// While the view's handle has keyboard focus.
    KeyboardFocus(FocusHandle, Rgba),
    /// While the view's handle has keyboard focus, inside the view's outline.
    KeyboardFocusInside(FocusHandle, Rgba),
    /// For as long as the view's owner passes a color.
    Shown(Rgba),
}

/// A view with a ring around it. The ring is an outline that follows the view's
/// own, 3 points outside it, so it leaves the view's fill as it is, or just inside
/// it for a view that a scrolling list clips. It takes no layout space and no
/// pointer input.
pub struct Ringed<E> {
    view: E,
    ring: Option<Ring>,
    /// The color of the view's edge, which stays whether or not the view shows its ring.
    edge: Option<Rgba>,
}

impl<E> Ringed<E> {
    /// Rings `view` in `color`, when there is one.
    pub fn new(view: E, color: Option<Rgba>) -> Self {
        Self::with(view, color.map(Ring::Shown))
    }

    /// Rings `view` inside its outline in `color` while `focus` has keyboard focus.
    pub fn inside_while_focused(view: E, focus: &FocusHandle, color: Rgba) -> Self {
        Self::with(view, Some(Ring::KeyboardFocusInside(focus.clone(), color)))
    }

    pub(crate) fn with(view: E, ring: Option<Ring>) -> Self {
        Self { view, ring, edge: None }
    }

    pub(crate) fn edged(mut self, color: Option<Rgba>) -> Self {
        self.edge = color;
        self
    }

    pub(crate) fn show(&mut self, color: Option<Rgba>) {
        self.ring = color.map(Ring::Shown);
    }
}

impl<E: InteractiveElement> Ringed<E> {
    pub(crate) fn interactivity(&mut self) -> &mut Interactivity {
        self.view.interactivity()
    }
}

impl<E> Element for Ringed<E>
where
    E: Element<PrepaintState = Option<Hitbox>> + InteractiveElement,
{
    type RequestLayoutState = E::RequestLayoutState;
    type PrepaintState = E::PrepaintState;

    fn id(&self) -> Option<ElementId> {
        Element::id(&self.view)
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        Element::source_location(&self.view)
    }

    fn a11y_role(&self) -> Option<Role> {
        self.view.a11y_role()
    }

    fn write_a11y_info(&self, node: &mut Node) {
        self.view.write_a11y_info(node);
    }

    fn a11y_synthetic_children(
        &mut self,
        prepaint: &mut Self::PrepaintState,
        builder: &mut A11ySubtreeBuilder,
    ) {
        self.view.a11y_synthetic_children(prepaint, builder);
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.view.request_layout(id, inspector, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.view.prepaint(id, inspector, bounds, layout, window, cx)
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.view.paint(id, inspector, bounds, layout, prepaint, window, cx);
        let keyboard_on =
            |focus: &FocusHandle| focus.is_focused(window) && window.last_input_was_keyboard();
        let ring = match &self.ring {
            Some(Ring::Shown(color)) => Some((*color, WIDTH)),
            Some(Ring::KeyboardFocus(focus, color)) if keyboard_on(focus) => Some((*color, WIDTH)),
            Some(Ring::KeyboardFocusInside(focus, color)) if keyboard_on(focus) => {
                Some((*color, px(0.)))
            }
            _ => None,
        };
        if ring.is_none() && self.edge.is_none() {
            return;
        }
        let style = self.view.interactivity().compute_style(id, prepaint.as_ref(), window, cx);
        if style.visibility == Visibility::Hidden {
            return;
        }
        if let Some(color) = self.edge {
            paint_edge(&style, bounds, color, window);
        }
        if let Some((color, reach)) = ring {
            paint_ring(&style, bounds, reach, color, window);
        }
    }
}

/// Paints the outline of a view that drew `style` in `bounds`, `reach` past its own.
fn paint_ring(
    style: &Style,
    bounds: Bounds<Pixels>,
    reach: Pixels,
    color: Rgba,
    window: &mut Window,
) {
    paint_outline(style, bounds.dilate(reach), reach, Edges::all(WIDTH), color, window);
}

/// Paints the edge of a view that drew `style` in `bounds`: a ring just around the view and a
/// drop along the ring's bottom. Both are outlines outside the view, so a fill that shows what
/// is under it shows no edge through it, as a `box-shadow` of CSS shows none. GPUI's shadows
/// fill their whole shape, under the view included.
fn paint_edge(style: &Style, bounds: Bounds<Pixels>, color: Rgba, window: &mut Window) {
    // Whole device pixels, at least one. GPUI rounds each side of a quad to the nearest pixel,
    // which would move a part of a pixel onto the view on two of its sides.
    let scale = window.scale_factor();
    let line = px((EDGE.as_f32() * scale).round().max(1.) / scale);
    let ring = bounds.dilate(line);
    paint_outline(style, ring, line, Edges::all(line), color, window);
    let mut drop = ring;
    drop.origin.y += line;
    let bottom = Edges { bottom: line, ..Default::default() };
    paint_outline(style, drop, line, bottom, color, window);
}

/// Paints the lines of `widths` inside `bounds`, which reach `reach` past the view that drew
/// `style`, rounded as that view's corners are.
fn paint_outline(
    style: &Style,
    bounds: Bounds<Pixels>,
    reach: Pixels,
    widths: Edges<Pixels>,
    color: Rgba,
    window: &mut Window,
) {
    let radii = style
        .corner_radii
        .to_pixels(window.rem_size())
        .map(|radius| *radius + reach)
        .clamp_radii_for_quad_size(bounds.size);
    window.paint_quad(quad(
        bounds,
        radii,
        transparent_black(),
        widths,
        color.opacity(style.opacity.unwrap_or(1.)),
        BorderStyle::Solid,
    ));
}
