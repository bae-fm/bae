use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::theme::{
    GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeSpace,
};
use bae_gpui_bae_kit_views::{
    control::{symbol, Control, OnReturn},
    shot_elements::{Role, Semantics},
    AnchorBounds, GpuiCheckbox, MovedDown,
};
use bae_gpui_services::header_collapse::HeaderCollapse;
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, InteractiveElement, IntoElement, LayoutId, ParentElement, Pixels,
    SharedString, StatefulInteractiveElement, Styled, Window,
};

type OpenMenu = Box<dyn Fn(&mut Window, &mut App)>;

/// The view's name, which opens the menu of the library's views.
pub struct GpuiLibraryViewTitle {
    pub control: Control,
    /// Where the name is in the window, which its menu opens under.
    pub anchor: AnchorBounds,
    pub menu_open: bool,
    pub open_menu: OpenMenu,
}

/// The view's controls, after its name.
pub struct GpuiHeadingControls {
    pub row: AnyElement,
    pub shape: GpuiHeadingControlsShape,
}

/// What the heading's height and the controls' place in it follow from.
#[derive(Clone, Copy)]
pub struct GpuiHeadingControlsShape {
    /// How tall the row is.
    pub height: Pixels,
    /// The row holds a checkbox, whose box's bottom stands on the name's
    /// baseline. Without one, the controls' text stands on it.
    pub holds_checkbox: bool,
}

/// The heading above what the Library shows.
pub enum GpuiLibraryHeading {
    /// A page opened in place shows Back alone.
    Back(AnyElement),
    /// The view's name, with Back before it when the Library has somewhere to
    /// go back to, and the view's controls after it.
    Titled {
        back: Option<AnyElement>,
        title: GpuiLibraryViewTitle,
        controls: Option<GpuiHeadingControls>,
        /// The heading spans the window instead of the Library's column.
        full_width: bool,
        /// How collapsed the heading is, which the view below it changes as it
        /// scrolls. The heading reads it as it lays out, so that no view's
        /// inputs change while the person scrolls.
        collapse: Rc<RefCell<HeaderCollapse>>,
    },
}

impl GpuiLibraryHeading {
    pub fn element(self, theme: GpuiTheme) -> AnyElement {
        match self {
            // Back alone stands further from the edges than the name does.
            Self::Back(back) => Self::row(false)
                .py(ThemeSpace::GROUP)
                .px(ThemeSpace::SECTION)
                .child(back)
                .into_any_element(),
            Self::Titled { back, title, controls, full_width, collapse } => {
                let parts = TitledParts { back, title, controls, full_width };
                Titled { parts: Some(parts), collapse, theme }.into_any_element()
            }
        }
    }

    /// How tall the titled heading is at `collapse`, which runs from 0, at
    /// full size, to 1, collapsed: a straight line between the heights its
    /// content needs at the two. `controls` is none for a heading with no
    /// controls.
    pub fn height(controls: Option<GpuiHeadingControlsShape>, collapse: f32, cx: &App) -> Pixels {
        let end = |collapse| {
            let (top, line, bottom) = TitledParts::lines(collapse);
            // Back is shorter than the name's line.
            let content = controls.map_or(line, |controls| {
                line.max(TitledParts::lowered_room(collapse, controls, cx)).max(controls.height)
            });
            top + content + bottom
        };
        let (open, collapsed) = (end(0.), end(1.));
        open + (collapsed - open) * collapse
    }

    fn row(full_width: bool) -> gpui::Div {
        div()
            .w_full()
            .when(!full_width, |row| row.max_w(px(1240.)).mx_auto())
            .flex()
            .items_center()
            .gap(ThemeSpace::GROUP)
    }
}

struct TitledParts {
    back: Option<AnyElement>,
    title: GpuiLibraryViewTitle,
    controls: Option<GpuiHeadingControls>,
    full_width: bool,
}

impl TitledParts {
    /// The top padding, the name's line and the bottom padding.
    fn lines(collapse: f32) -> (Pixels, Pixels, Pixels) {
        let line = |style: GpuiThemeTextStyle| {
            style.line_height.expect("the heading's text roles specify a line height")
        };
        let between = |open: Pixels, collapsed: Pixels| open + (collapsed - open) * collapse;
        (
            between(ThemeSpace::PAGE * 2., ThemeSpace::GROUP),
            between(line(GpuiThemeTextStyle::DISPLAY), line(GpuiThemeTextStyle::TITLE)),
            between(ThemeSpace::PAGE, ThemeSpace::GROUP),
        )
    }

    /// The name's text style and size at `collapse`.
    fn name(collapse: f32) -> (GpuiThemeTextStyle, Pixels) {
        let typography =
            if collapse < 0.5 { GpuiThemeTextStyle::DISPLAY } else { GpuiThemeTextStyle::TITLE };
        let size = GpuiThemeTextStyle::DISPLAY.size
            + (GpuiThemeTextStyle::TITLE.size - GpuiThemeTextStyle::DISPLAY.size) * collapse;
        (typography, size)
    }

    /// How far the name's baseline is below the controls' line when both are
    /// centered in one row. The line is the bottom of a checkbox's box, or else
    /// the controls' text's baseline.
    fn apart(collapse: f32, checkbox: bool, cx: &App) -> Pixels {
        let (typography, size) = Self::name(collapse);
        let below_middle = if checkbox {
            GpuiCheckbox::box_side(false) / 2.
        } else {
            let body = &GpuiThemeTextStyle::BODY;
            body.baseline_below_middle(body.size, cx)
        };
        typography.baseline_below_middle(size, cx) - below_middle
    }

    /// The height that holds controls lowered to the name's baseline.
    fn lowered_room(collapse: f32, controls: GpuiHeadingControlsShape, cx: &App) -> Pixels {
        let (_, line, _) = Self::lines(collapse);
        Self::apart(collapse, controls.holds_checkbox, cx) + (line + controls.height) / 2.
    }

    /// The row at `collapse`, which runs from 0, at full size, to 1,
    /// collapsed.
    fn element(self, collapse: f32, theme: GpuiTheme, cx: &App) -> AnyElement {
        let Self { back, title, controls, full_width } = self;
        let (top, line, bottom) = Self::lines(collapse);
        let (typography, size) = Self::name(collapse);
        let shape = controls.as_ref().map(|controls| controls.shape);
        let height = GpuiLibraryHeading::height(shape, collapse, cx);
        let chevron = if collapse < 0.5 { GpuiThemeIcon::MEDIUM } else { GpuiThemeIcon::BADGE };
        let name: SharedString = title.control.label.clone();
        let baseline = typography.baseline_below_middle(size, cx);
        let button = typography
            .styled_div(true)
            .text_size(size)
            .line_height(line)
            .flex()
            .items_center()
            .gap(if collapse < 0.5 {
                ThemeSpace::RELATED + ThemeSpace::LINE
            } else {
                ThemeSpace::COMPACT
            })
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(name.clone())
            // The chevron's box stands on the name's baseline.
            .child(
                symbol(
                    "expand_more.svg",
                    chevron.symbol_size(),
                    theme.color(GpuiThemeColor::TEXT_SECONDARY),
                )
                .relative()
                .top(baseline - chevron.symbol_size() / 2.),
            );
        let mut semantics = Semantics::new(Role::Popup, "Button");
        semantics.label = Some(name.to_string());
        let view =
            title.control.element(button, gpui::Role::Button, theme).aria_expanded(title.menu_open);
        let record = title.anchor.record();
        let button = title
            .control
            .action(view, OnReturn::PassOn, title.open_menu)
            .menu(true)
            .observed(semantics, cx);
        let button = div().relative().flex().child(button).child(record);
        // The name's baseline and the controls' line meet as the Mac's do: the
        // one that reaches higher from the top of the row stays there, and the
        // other moves down to it.
        let apart = Self::apart(collapse, shape.is_some_and(|shape| shape.holds_checkbox), cx);
        let room = shape.map(|shape| Self::lowered_room(collapse, shape, cx));
        // As tall as the row, which tells the name how much taller than its
        // line the row is, and as wide as the controls leave it, which keeps
        // them at the row's end.
        let button = div()
            .flex_grow(1.)
            .self_stretch()
            .when_some(room, |button, room| button.min_h(room))
            .flex()
            .flex_col()
            .items_start()
            .child(button);
        let button = MovedDown::new(button, move |row, _| ((row - line) / 2. - apart).max(px(0.)));
        let controls = controls.map(|GpuiHeadingControls { row, .. }| {
            let row =
                div().self_stretch().flex().items_center().gap(ThemeSpace::RELATED).child(row);
            // As tall as the row too: a row taller than the name's line already
            // puts the controls' middle lower.
            MovedDown::new(row, move |height, _| {
                (apart - (height - line).max(px(0.)) / 2.).max(px(0.))
            })
        });
        GpuiLibraryHeading::row(full_width)
            .debug_selector(|| "library-heading".into())
            .h(height)
            .pt(top)
            .pb(bottom)
            .px(ThemeSpace::EDGE + ThemeSpace::COMPACT)
            .when_some(back, |row, back| row.child(back))
            .child(button)
            .children(controls)
            .into_any_element()
    }
}

/// The titled heading, which builds its row from the collapse as it lays out.
struct Titled {
    parts: Option<TitledParts>,
    collapse: Rc<RefCell<HeaderCollapse>>,
    theme: GpuiTheme,
}

impl Element for Titled {
    type RequestLayoutState = AnyElement;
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
    ) -> (LayoutId, AnyElement) {
        let parts = self.parts.take().expect("an element lays out once");
        let collapse = self.collapse.borrow().progress();
        let mut row = parts.element(collapse, self.theme, cx);
        (row.request_layout(window, cx), row)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        row: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        row.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        row: &mut AnyElement,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        row.paint(window, cx);
    }
}
