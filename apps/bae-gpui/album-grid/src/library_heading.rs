use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::theme::{
    GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeSpace,
};
use bae_gpui_bae_kit_views::{
    control::{symbol, Control, OnReturn},
    shot_elements::{Role, Semantics},
    AnchorBounds,
};
use bae_gpui_services::header_collapse::HeaderCollapse;
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, ParentElement, Pixels, SharedString,
    StatefulInteractiveElement, Styled, Window,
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

/// The heading above what the Library shows.
pub enum GpuiLibraryHeading {
    /// A page opened in place shows Back alone.
    Back(AnyElement),
    /// The view's name, with Back before it when the Library has somewhere to
    /// go back to, and the view's controls after it.
    Titled {
        back: Option<AnyElement>,
        title: GpuiLibraryViewTitle,
        controls: Option<AnyElement>,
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
    controls: Option<AnyElement>,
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

    /// The row at `collapse`, which runs from 0, at full size, to 1,
    /// collapsed.
    fn element(self, collapse: f32, theme: GpuiTheme, cx: &App) -> AnyElement {
        let Self { back, title, controls, full_width } = self;
        let (top, line, bottom) = Self::lines(collapse);
        let typography =
            if collapse < 0.5 { GpuiThemeTextStyle::DISPLAY } else { GpuiThemeTextStyle::TITLE };
        let size = GpuiThemeTextStyle::DISPLAY.size
            + (GpuiThemeTextStyle::TITLE.size - GpuiThemeTextStyle::DISPLAY.size) * collapse;
        let chevron = if collapse < 0.5 { GpuiThemeIcon::MEDIUM } else { GpuiThemeIcon::BADGE };
        let name: SharedString = title.control.label.clone();
        let baseline = typography.baseline_below_middle(size, cx);
        // The name stands this far above the middle of its row, so that its
        // baseline meets that of the controls' body text, centered in the row.
        let body = &GpuiThemeTextStyle::BODY;
        let raise = baseline - body.baseline_below_middle(body.size, cx);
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
            .when(controls.is_some(), |button| button.relative().top(-raise))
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
        GpuiLibraryHeading::row(full_width)
            .pt(top)
            .pb(bottom)
            .px(ThemeSpace::EDGE + ThemeSpace::COMPACT)
            .when_some(back, |row, back| row.child(back))
            .child(button)
            .children(controls.map(|controls| {
                div().ml_auto().flex().items_center().gap(ThemeSpace::RELATED).child(controls)
            }))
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
