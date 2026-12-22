use std::{
    cell::{Cell, OnceCell},
    rc::Rc,
};

use bae_gpui_bae_kit::theme::GpuiTheme;
use gpui::{
    accesskit::{HasPopup, Node},
    point,
    prelude::FluentBuilder,
    px, AccessibleAction, AnyElement, App, AppContext, Bounds, BoxShadow, ClickEvent, Div, Element,
    ElementId, FocusHandle, GlobalElementId, InspectorElementId, InteractiveElement, IntoElement,
    KeyboardButton, LayoutId, MouseButton, ParentElement, Pixels, Role, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Window, WindowControlArea,
};

use crate::{
    focus::ConfirmControl,
    shot_elements::{self, Semantics},
};

/// The identity and availability of a control supplied by its view.
pub struct Control {
    pub id: ElementId,
    pub label: SharedString,
    pub focus: FocusHandle,
    pub enabled: bool,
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
        }
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.focus = self.focus.tab_stop(tab_stop);
        self
    }

    pub fn element(&self, view: Div, role: Role, theme: GpuiTheme) -> Stateful<Div> {
        let debug_id = self.id.to_string();
        view.id(self.id.clone())
            .debug_selector(|| debug_id)
            .role(role)
            .aria_label(self.label.clone())
            .when(self.enabled, |view| {
                view.track_focus(&self.focus).cursor_pointer().focus_visible(|style| {
                    style.shadow(vec![BoxShadow {
                        color: theme.accent().opacity(0.45).into(),
                        offset: point(px(0.), px(0.)),
                        blur_radius: px(0.),
                        spread_radius: px(3.),
                        inset: false,
                    }])
                })
            })
    }

    pub fn action(
        &self,
        view: Stateful<Div>,
        default: bool,
        action: impl Fn(&mut Window, &mut App) + 'static,
    ) -> ControlElement {
        self.bind_action(view, default, false, action)
    }

    pub fn native_caption_action(
        &self,
        view: Stateful<Div>,
        area: WindowControlArea,
        action: impl Fn(&mut Window, &mut App) + 'static,
    ) -> ControlElement {
        self.bind_action(
            view.when(self.enabled, |view| view.window_control_area(area)),
            false,
            true,
            action,
        )
    }

    fn bind_action(
        &self,
        view: Stateful<Div>,
        default: bool,
        native_mouse: bool,
        action: impl Fn(&mut Window, &mut App) + 'static,
    ) -> ControlElement {
        let press = Rc::new(OnceCell::<Rc<Press>>::new());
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
            .when(default, |view| {
                view.on_action(move |_: &ConfirmControl, window, cx| {
                    action(window, cx);
                    cx.stop_propagation();
                })
            })
        });
        ControlElement { view, enabled: self.enabled, press: Some(press), menu: false }
    }
}

#[derive(Default)]
struct Press {
    mouse: Cell<bool>,
    space: Cell<bool>,
}

/// A div whose AccessKit node reports its disabled state.
pub struct ControlElement {
    view: Stateful<Div>,
    enabled: bool,
    press: Option<Rc<OnceCell<Rc<Press>>>>,
    menu: bool,
}

impl ControlElement {
    pub fn state(view: Stateful<Div>, enabled: bool) -> Self {
        Self { view, enabled, press: None, menu: false }
    }

    pub fn menu(mut self, menu: bool) -> Self {
        self.menu = menu;
        self
    }

    pub fn observed(self, semantics: Semantics, cx: &App) -> AnyElement {
        shot_elements::observed(self, semantics, cx)
    }
}

impl Element for ControlElement {
    type RequestLayoutState = <Stateful<Div> as Element>::RequestLayoutState;
    type PrepaintState = <Stateful<Div> as Element>::PrepaintState;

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
        if !self.enabled {
            node.set_disabled();
        }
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
    move |_, cx| cx.new(|_| GpuiHelpTag { label: label.clone(), theme }).into()
}

struct GpuiHelpTag {
    label: SharedString,
    theme: GpuiTheme,
}

impl gpui::Render for GpuiHelpTag {
    fn render(
        &mut self,
        #[cfg_attr(not(debug_assertions), allow(unused_variables))] window: &mut Window,
        #[cfg_attr(not(debug_assertions), allow(unused_variables))] cx: &mut gpui::Context<Self>,
    ) -> impl IntoElement {
        #[cfg(debug_assertions)]
        crate::view_work_counter::ViewWorkCounter::render(window, cx);
        use bae_gpui_bae_kit::theme::{
            GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace,
        };

        GpuiThemeTextStyle::CELL
            .styled_div(true)
            .rounded(ThemeRadius::CHIP)
            .bg(self.theme.surfaces().elevated)
            .border_1()
            .border_color(self.theme.color(GpuiThemeColor::HAIRLINE_STRONG))
            .shadow(vec![BoxShadow::new(
                px(0.),
                px(4.),
                self.theme.color(GpuiThemeColor::SHADOW).into(),
            )
            .blur_radius(px(12.))])
            .text_color(self.theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .px(ThemeSpace::COMPACT - ThemeSpace::HAIRLINE)
            .py(ThemeSpace::LINE - ThemeSpace::HAIRLINE)
            .child(self.label.clone())
    }
}
