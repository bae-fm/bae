//! The main window's parts as the window lays them out: the title bar across the top, the
//! section and the side pane side by side under it, the pane at the trailing side, and the
//! playback bar along the bottom.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::{Duration, Instant},
};

use bae_gpui_bae_kit::{text_direction::TextDirection, theme::GpuiTheme};
use bae_gpui_components::{SidePaneMotion, WindowFrame, SIDE_PANE_WIDTH};
use gpui::{
    div, ease_in_out, fill, point, px, size, AnyElement, AnyView, App, AvailableSpace, Bounds,
    Element, ElementId, GlobalElementId, HitboxBehavior, InspectorElementId, IntoElement, LayoutId,
    ParentElement, Pixels, Style, Styled, Window,
};

/// How long the section that leaves takes to fade out.
const SECTION_FADE: Duration = Duration::from_millis(200);

/// The section beside the side pane.
#[derive(Clone)]
pub struct MainWindowSection {
    pub view: AnyView,
    /// Whether the section moves its own content to its new places on the pane's clock, as
    /// the album grid does. It then takes the width it has once the pane stops at once, and
    /// any other section takes the width the pane leaves it on each frame.
    pub moves_itself: bool,
}

/// The section that left, while it fades out.
struct Leaving {
    section: MainWindowSection,
    /// When the fade began: none until the first draw without the section.
    since: Option<Instant>,
}

/// What the layout keeps from one draw of the window to the next.
pub struct MainWindowLayoutState {
    side_pane: Rc<SidePaneMotion>,
    shown: RefCell<Option<MainWindowSection>>,
    leaving: RefCell<Option<Leaving>>,
    /// Whether the pane that opens from closed has yet to show its surface alone.
    pane_content_waits: Cell<bool>,
}

impl MainWindowLayoutState {
    pub fn new(side_pane_open: bool) -> Self {
        Self {
            side_pane: Rc::new(SidePaneMotion::new(side_pane_open)),
            shown: RefCell::default(),
            leaving: RefCell::default(),
            pane_content_waits: Cell::default(),
        }
    }

    /// The pane's clock, for the views that move with the pane.
    pub fn side_pane(&self) -> Rc<SidePaneMotion> {
        self.side_pane.clone()
    }

    /// Turns the pane toward `open`.
    fn turn(&self, open: bool, now: Instant, still: bool) {
        let pane = &self.side_pane;
        let was_at_rest = !pane.is_moving(now);
        // The first frame of a pane that opens from closed waits for nothing its content
        // builds.
        if pane.turn(open, now, still) {
            self.pane_content_waits.set(open && !still && was_at_rest);
        }
    }

    /// Shows `section`, and keeps the one it replaces to fade it out.
    fn show(&self, section: &MainWindowSection, still: bool) {
        let before = self.shown.replace(Some(section.clone()));
        let Some(before) = before.filter(|before| before.view != section.view) else { return };
        *self.leaving.borrow_mut() = (!still).then(|| Leaving { section: before, since: None });
    }

    /// The section that still fades at `now`, with its opacity.
    fn leaving(&self, now: Instant) -> Option<(MainWindowSection, f32)> {
        let mut leaving = self.leaving.borrow_mut();
        let fading = leaving.as_mut()?;
        let faded = (now - *fading.since.get_or_insert(now)).div_duration_f32(SECTION_FADE);
        if faded >= 1. {
            *leaving = None;
            return None;
        }
        Some((fading.section.clone(), 1. - ease_in_out(faded)))
    }
}

/// The main window's layout. It takes its four parts as elements, and names no screen.
pub struct GpuiMainWindowLayout {
    pub state: Rc<MainWindowLayoutState>,
    pub side_pane_open: bool,
    pub title_bar: AnyElement,
    pub section: MainWindowSection,
    pub side_pane: AnyElement,
    pub playback_bar: AnyElement,
    pub direction: TextDirection,
    pub theme: GpuiTheme,
}

/// What a draw of the layout paints, in the order it paints.
pub struct LaidOut {
    leaving: Option<AnyElement>,
    section: AnyElement,
    /// Where the pane stands, and whether its content shows yet.
    pane: Option<(Bounds<Pixels>, bool)>,
}

impl Element for GpuiMainWindowLayout {
    type RequestLayoutState = ();
    type PrepaintState = LaidOut;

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
        let mut style = Style::default();
        style.size.width = gpui::relative(1.).into();
        style.size.height = gpui::relative(1.).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> LaidOut {
        let parts = self;
        let state = parts.state.clone();
        let now = cx.background_executor().now();
        let still = cx.reduce_motion();
        state.turn(parts.side_pane_open, now, still);
        state.show(&parts.section, still);
        let pane = &state.side_pane;
        let width = bounds.size.width;

        // Each bar is as tall as its content, and the section and the pane take the rest.
        let across = size(AvailableSpace::Definite(width), AvailableSpace::MinContent);
        let title_height = parts.title_bar.layout_as_root(across, window, cx).height;
        let bar_height = parts.playback_bar.layout_as_root(across, window, cx).height;
        let height = (bounds.size.height - title_height - bar_height).max(px(0.));
        let top = bounds.origin.y + title_height;
        let direction = parts.direction;
        // A screen reader reads the parts in the order they are prepainted.
        parts.title_bar.prepaint_at(bounds.origin, window, cx);

        let taken = pane.taken(now);
        let ends = pane.width_at_rest();
        // The section is at the leading side, and leaves the pane the trailing side.
        let section_bounds = |section: &MainWindowSection| {
            let pane_width = if section.moves_itself { ends } else { taken };
            let left = direction.left_from_trailing(bounds, pane_width, width - pane_width);
            Bounds::new(point(left, top), size(width - pane_width, height))
        };
        let place =
            |section: &MainWindowSection, opacity: f32, window: &mut Window, cx: &mut App| {
                let Bounds { origin, size } = section_bounds(section);
                let mut element = div()
                    .w(size.width)
                    .h(size.height)
                    .opacity(opacity)
                    .child(section.view.clone())
                    .into_any_element();
                let available = size.map(AvailableSpace::Definite);
                element.prepaint_as_root(origin, available, window, cx);
                element
            };
        let leaving = state.leaving(now).map(|(section, opacity)| {
            let element = place(&section, opacity, window, cx);
            // The section that left takes no pointer: the one that stays is prepainted
            // over what blocks it.
            window.insert_hitbox(section_bounds(&section), HitboxBehavior::BlockMouse);
            element
        });
        let section = place(&parts.section, 1., window, cx);

        let shows_pane = pane.is_open() || pane.is_moving(now);
        let pane_part = shows_pane.then(|| {
            // The pane comes in from beyond the window's trailing edge.
            let left =
                direction.left_from_trailing(bounds, taken - SIDE_PANE_WIDTH, SIDE_PANE_WIDTH);
            let area = Bounds::new(point(left, top), size(SIDE_PANE_WIDTH, height));
            // Nothing under the pane takes the pointer.
            if pane.is_open() {
                window.insert_hitbox(area, HitboxBehavior::BlockMouse);
            }
            // The content of a pane that opens from closed waits for the frame after the
            // one that shows the pane's surface.
            let content = !state.pane_content_waits.get();
            if !content {
                let state = state.clone();
                window.on_next_frame(move |_, _| state.pane_content_waits.set(false));
            } else {
                let available = area.size.map(AvailableSpace::Definite);
                parts.side_pane.prepaint_as_root(area.origin, available, window, cx);
            }
            // A pane on its way out takes no pointer itself.
            if !pane.is_open() {
                window.insert_hitbox(area, HitboxBehavior::BlockMouse);
            }
            (area, content)
        });
        parts.playback_bar.prepaint_at(point(bounds.origin.x, top + height), window, cx);

        // The views that move with the pane have begun its springs, or nothing else has.
        if pane.is_moving(now) {
            pane.begin(now);
        }
        if pane.is_moving(now) || leaving.is_some() {
            window.request_animation_frame();
        }
        LaidOut { leaving, section, pane: pane_part }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        laid: &mut LaidOut,
        window: &mut Window,
        cx: &mut App,
    ) {
        let surfaces = self.theme.surfaces();
        // The page shows in the space the pane has yet to cover. It reaches the window's four
        // corners.
        let corners = WindowFrame::for_window(window).corner_radii();
        window.paint_quad(fill(bounds, surfaces.background).corner_radii(corners));
        self.title_bar.paint(window, cx);
        laid.section.paint(window, cx);
        if let Some(leaving) = &mut laid.leaving {
            leaving.paint(window, cx);
        }
        if let Some((area, content)) = laid.pane {
            window.paint_quad(fill(area, surfaces.surface));
            if content {
                self.side_pane.paint(window, cx);
            }
        }
        self.playback_bar.paint(window, cx);
    }
}
