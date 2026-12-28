use std::{
    cell::{Cell, OnceCell},
    rc::Rc,
};

use bae_gpui_bae_kit::theme::GpuiTheme;
use gpui::{
    accesskit::{HasPopup, Node},
    prelude::FluentBuilder,
    A11ySubtreeBuilder, AccessibleAction, AnyElement, App, AppContext, Bounds, ClickEvent, Div,
    Element, ElementId, FocusHandle, GlobalElementId, InspectorElementId, InteractiveElement,
    Interactivity, IntoElement, KeyboardButton, LayoutId, MouseButton, ParentElement, Pixels, Role,
    SharedString, Stateful, StatefulInteractiveElement, StyleRefinement, Styled, Window,
    WindowControlArea,
};

use crate::{
    focus::{ConfirmControl, PressDefault},
    ring::{focus_color, Ring, Ringed},
    shot_elements::{self, Semantics},
};

/// The key context of a control, which a window's shortcut names to leave the
/// keys of a focused control to it.
pub const CONTEXT: &str = "BaeControl";

/// What Return does with a control.
#[derive(Clone, Copy)]
pub enum OnReturn {
    /// The control passes Return on to its surface.
    PassOn,
    /// The control presses itself on Return while it has the focus.
    PressItself,
    /// The control is its surface's default button, which Return presses from
    /// anywhere in the surface that does not answer Return itself.
    SurfaceDefault,
}

/// The identity and availability of a control supplied by its view.
pub struct Control {
    pub id: ElementId,
    pub label: SharedString,
    pub focus: FocusHandle,
    pub enabled: bool,
    /// Takes no press for now, and looks and reads as it otherwise does.
    pub held: bool,
}

impl Control {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        focus: &FocusHandle,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            focus: focus.clone().tab_stop(true),
            enabled: true,
            held: false,
        }
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn held(mut self, held: bool) -> Self {
        self.held = held;
        self
    }

    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.focus = self.focus.tab_stop(tab_stop);
        self
    }

    pub fn element(&self, view: Div, role: Role, theme: GpuiTheme) -> ControlView {
        let debug_id = self.id.to_string();
        let name = self.label.clone();
        let view = view
            .id(self.id.clone())
            // A focused control takes its keys before the window's shortcuts.
            .key_context(CONTEXT)
            .debug_selector(|| debug_id)
            .role(role)
            .aria_label(self.label.clone())
            .when(self.enabled, |view| view.track_focus(&self.focus).cursor_pointer());
        let ring =
            self.enabled.then(|| Ring::KeyboardFocus(self.focus.clone(), focus_color(theme)));
        let off_focus = (!self.enabled).then(|| self.focus.clone().tab_stop(false));
        ControlView { view, name, ring, edge: None, off_focus }
    }

    /// The element of a control that handles its input itself, as the stepper
    /// does with its arrows and keys.
    pub fn state(&self, view: ControlView) -> ControlElement {
        ControlElement {
            view: Ringed::with(view.view, view.ring).edged(view.edge),
            off_focus: view.off_focus,
            enabled: self.enabled,
            press: None,
            menu: false,
            modal: false,
        }
    }

    pub fn action(
        &self,
        view: ControlView,
        on_return: OnReturn,
        action: impl Fn(&mut Window, &mut App) + 'static,
    ) -> ControlElement {
        self.bind_action(view, on_return, false, action)
    }

    /// `view` as this control's button, which `press` answers.
    pub fn pressed_button(
        &self,
        view: ControlView,
        on_return: OnReturn,
        press: impl Fn(&mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let mut semantics = Semantics::new(shot_elements::Role::Button, "Button");
        semantics.label = Some(self.label.to_string());
        semantics.enabled = self.enabled;
        shot_elements::shot_button(self.action(view, on_return, press), semantics, &self.focus, cx)
    }

    pub fn native_caption_action(
        &self,
        view: ControlView,
        area: WindowControlArea,
        action: impl Fn(&mut Window, &mut App) + 'static,
    ) -> ControlElement {
        self.bind_action(
            view.when(self.enabled, |view| view.window_control_area(area)),
            OnReturn::PassOn,
            true,
            action,
        )
    }

    fn bind_action(
        &self,
        view: ControlView,
        on_return: OnReturn,
        native_mouse: bool,
        action: impl Fn(&mut Window, &mut App) + 'static,
    ) -> ControlElement {
        let press = Rc::new(OnceCell::<Rc<Press>>::new());
        let held = self.held;
        let action = move |window: &mut Window, cx: &mut App| {
            if !held {
                action(window, cx);
            }
        };
        let view = view.when(self.enabled, |view| {
            let pointer = press.clone();
            let keyboard = press.clone();
            let click = press.clone();
            let action = Rc::new(action);
            let reader = action.clone();
            let activate = action.clone();
            let focus = self.focus.clone();
            view.on_mouse_down(MouseButton::Left, move |_, _, _| {
                pointer.get().expect("painted control").mouse.set(true);
            })
            .on_key_down(move |event, window, _| {
                if focus.is_focused(window)
                    && event.keystroke.key == "space"
                    && !event.keystroke.modifiers.modified()
                {
                    keyboard.get().expect("painted control").space.set(true);
                }
            })
            .on_click(move |event, window, cx| {
                let press = click.get().expect("painted control");
                let released = match event {
                    ClickEvent::Mouse(_) => press.mouse.replace(false) && !native_mouse,
                    ClickEvent::Touch(_) => true,
                    ClickEvent::Keyboard(event) => {
                        event.button == KeyboardButton::Space && press.space.replace(false)
                    }
                };
                if released {
                    activate(window, cx);
                    cx.stop_propagation();
                }
            })
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| reader(window, cx))
            .map(|view| match on_return {
                OnReturn::PassOn => view,
                OnReturn::PressItself => view.on_action(move |_: &ConfirmControl, window, cx| {
                    action(window, cx);
                    cx.stop_propagation();
                }),
                OnReturn::SurfaceDefault => view.on_action(move |_: &PressDefault, window, cx| {
                    action(window, cx);
                    cx.stop_propagation();
                }),
            })
        });
        ControlElement {
            view: Ringed::with(view.view, view.ring).edged(view.edge),
            off_focus: view.off_focus,
            enabled: self.enabled,
            press: Some(press),
            menu: false,
            modal: false,
        }
    }
}

/// A control's view before its input is bound. It is no element:
/// `Control::action`, `Control::native_caption_action` or `Control::state` makes
/// it one, which rings it while it has keyboard focus.
pub struct ControlView {
    view: Stateful<Div>,
    name: SharedString,
    ring: Option<Ring>,
    edge: Option<gpui::Rgba>,
    off_focus: Option<FocusHandle>,
}

impl ControlView {
    /// Draw a thin ring and drop in `color` around the control, which give a button with a
    /// control's fill its edge on a pale surface.
    pub fn edged(mut self, color: gpui::Rgba) -> Self {
        self.edge = Some(color);
        self
    }

    /// Give the control a help tag that says `help`, which is also its description to a screen
    /// reader where the control's name leaves those words out.
    pub fn help_tag(self, help: SharedString, theme: GpuiTheme) -> Self {
        let left_out = !self.name.contains(help.as_ref());
        self.when(left_out, |view| view.aria_description(help.clone()))
            .tooltip(help_tip(help, theme))
    }
}

impl Styled for ControlView {
    fn style(&mut self) -> &mut StyleRefinement {
        self.view.style()
    }
}

impl InteractiveElement for ControlView {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.view.interactivity()
    }
}

impl StatefulInteractiveElement for ControlView {}

impl ParentElement for ControlView {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.view.extend(elements);
    }
}

impl FluentBuilder for ControlView {}

#[derive(Default)]
struct Press {
    mouse: Cell<bool>,
    space: Cell<bool>,
}

/// A div whose AccessKit node reports its disabled state.
pub struct ControlElement {
    view: Ringed<Stateful<Div>>,
    /// The focus of a control that is off, which is no tab stop. The element tracks it only
    /// while it has the keyboard, so the control keeps the keyboard and its place in Tab's
    /// order, and a press on the control does not give it the keyboard.
    off_focus: Option<FocusHandle>,
    enabled: bool,
    press: Option<Rc<OnceCell<Rc<Press>>>>,
    menu: bool,
    modal: bool,
}

impl ControlElement {
    pub fn state(view: Stateful<Div>, enabled: bool) -> Self {
        Self {
            view: Ringed::new(view, None),
            off_focus: None,
            enabled,
            press: None,
            menu: false,
            modal: false,
        }
    }

    /// Rings the element in `color`, when there is one.
    pub fn ringed(mut self, color: Option<gpui::Rgba>) -> Self {
        self.view.show(color);
        self
    }

    /// A dialog that keeps assistive technology inside it while it is open.
    pub fn modal(view: Stateful<Div>) -> Self {
        Self { modal: true, ..Self::state(view, true) }
    }

    pub fn menu(mut self, menu: bool) -> Self {
        self.menu = menu;
        self
    }

    pub fn observed(self, semantics: Semantics, cx: &App) -> AnyElement {
        shot_elements::observed(self, semantics, cx)
    }
}

/// An element whose focus is set once its window is at hand.
struct Tracking<'a>(&'a mut Interactivity);

impl InteractiveElement for Tracking<'_> {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.0
    }
}

impl Element for ControlElement {
    type RequestLayoutState = <Ringed<Stateful<Div>> as Element>::RequestLayoutState;
    type PrepaintState = <Ringed<Stateful<Div>> as Element>::PrepaintState;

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
        if self.menu {
            node.set_has_popup(HasPopup::Menu);
        }
        if self.modal {
            node.set_modal();
        }
        if !self.enabled {
            node.set_disabled();
        }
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
        if let Some(focus) = self.off_focus.take_if(|focus| focus.is_focused(window)) {
            Tracking(self.view.interactivity()).track_focus(&focus);
        }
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
        if let Some(slot) = &self.press {
            window.with_element_state(id.expect("control id"), |previous: Option<Rc<Press>>, _| {
                let press = if self.enabled { previous.unwrap_or_default() } else { Rc::default() };
                slot.get_or_init(|| press.clone());
                ((), press)
            });
        }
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
    }
}

/// Compose a translucent interaction fill over a control's face.
pub fn over(base: gpui::Rgba, tint: gpui::Rgba) -> gpui::Rgba {
    let underneath = base.a * (1. - tint.a);
    let alpha = tint.a + underneath;
    if alpha == 0. {
        return base;
    }
    gpui::Rgba {
        r: (base.r * underneath + tint.r * tint.a) / alpha,
        g: (base.g * underneath + tint.g * tint.a) / alpha,
        b: (base.b * underneath + tint.b * tint.a) / alpha,
        a: alpha,
    }
}

pub fn symbol(path: &'static str, size: Pixels, color: gpui::Rgba) -> gpui::Svg {
    gpui::svg()
        .data(
            bae_gpui_bae_kit::assets::symbol_bytes(path)
                .expect("the design system ships this symbol"),
        )
        .size(size)
        .text_color(color)
        .flex_none()
}

pub fn help_tip(
    label: SharedString,
    theme: GpuiTheme,
) -> impl Fn(&mut Window, &mut App) -> gpui::AnyView {
    move |_, cx| cx.new(|_| HelpTagView { label: label.clone(), theme }).into()
}

struct HelpTagView {
    label: SharedString,
    theme: GpuiTheme,
}

impl gpui::Render for HelpTagView {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        crate::view_work_counter::ViewWorkCounter::render(window, cx);
        crate::GpuiHelpTag { text: self.label.clone(), theme: self.theme }
    }
}
