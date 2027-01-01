use std::{cell::Cell, rc::Rc};

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::Control,
    focus::{CloseWindow, SetWindowMaximized},
    ButtonAction, GpuiDivider, WindowFrame,
};
use gpui::{
    deferred, div, prelude::FluentBuilder, px, AnyElement, AnyView, App, CursorStyle, Deferred,
    Div, FocusHandle, InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels,
    ResizeEdge, Styled, Tiling, Window, WindowControlArea,
};

use crate::{title_trailing::TitleTrailing, GpuiIconButton, IconButtonLook, SearchFieldPlace};

/// The frame and keyboard focus for one window.
pub struct GpuiWindow {
    minimize: FocusHandle,
    zoom: FocusHandle,
    close: FocusHandle,
}

/// What the main window's title bar has beside the window's buttons.
pub struct WindowToolbar {
    /// In the middle of the window.
    pub tabs: AnyElement,
    /// The search field, which is narrower than a search field gets where the bar is short of
    /// room.
    pub search: AnyView,
    /// What ends the bar after the field.
    pub controls: AnyElement,
    /// The room the controls take at their widest. The field leaves them that much, so a
    /// control that comes or goes leaves the field's width alone.
    pub controls_room: Pixels,
    /// Where the bar records the field's place.
    pub search_place: Rc<Cell<Option<SearchFieldPlace>>>,
}

/// The title bar of a window that shows its name: the name, a control in the middle, and the
/// controls before the window's buttons, which keep their width.
pub struct TitledToolbar {
    pub title: AnyElement,
    /// None in a window with no such control.
    pub center: Option<AnyElement>,
    pub controls: AnyElement,
}

/// How tall the title bar of a window that shows its name is.
const TITLED_BAR: Pixels = px(52.);

/// How tall the main window's title bar is.
const TITLE_BAR: Pixels = px(56.);

/// What a window's title row shows beside the window's buttons.
enum TitleBar {
    Empty,
    Titled(TitledToolbar),
}

impl GpuiWindow {
    pub fn new(cx: &App) -> Self {
        Self::with_tab_index(0, cx)
    }

    /// The caption of a window whose content comes before the caption buttons in
    /// the keyboard order.
    pub fn after_content(cx: &App) -> Self {
        Self::with_tab_index(1, cx)
    }

    fn with_tab_index(index: isize, cx: &App) -> Self {
        let handle = || cx.focus_handle().tab_index(index);
        Self { minimize: handle(), zoom: handle(), close: handle() }
    }

    pub fn frame(
        &self,
        frame: WindowFrame,
        content: Div,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> Div {
        self.draw(frame, content, TitleBar::Empty, theme, strings, cx)
    }

    /// The frame of a window whose content has its own title bar with the window's buttons.
    pub fn bare_frame(&self, frame: WindowFrame, content: Div, theme: GpuiTheme) -> Div {
        let body = Self::body(theme).child(content);
        Self::decorated(body, frame, theme)
    }

    /// The main window's title bar, which its content draws: the tabs in the middle, then the
    /// search field, the controls and, where the app draws them, the window's buttons, faint
    /// while the window is `inactive`.
    pub fn title_bar(
        &self,
        frame: WindowFrame,
        inactive: bool,
        toolbar: WindowToolbar,
        theme: GpuiTheme,
        strings: &Strings,
        window: &Window,
        cx: &App,
    ) -> Div {
        let buttons = self.buttons(frame, inactive, theme, strings, cx);
        let WindowToolbar { tabs, search, controls, controls_room, search_place } = toolbar;
        let direction = TextDirection::translated(strings);
        let trailing = TitleTrailing {
            direction,
            drag: drag_region(frame).size_full().into_any_element(),
            search: Some(search),
            controls,
            controls_room,
            search_place,
        };
        // The two sides are as wide as each other, which puts the tabs in the middle.
        let side = || div().flex_1().min_w_0().flex().items_stretch();
        div()
            .relative()
            .w_full()
            .h(TITLE_BAR)
            .flex_none()
            .flex()
            .items_stretch()
            .px(ThemeSpace::EDGE)
            .gap(ThemeSpace::GROUP)
            .child(side().child(drag_region(frame)))
            .child(div().flex_none().flex().items_center().child(tabs))
            .child(
                side()
                    .child(trailing)
                    .children(buttons.map(|buttons| after_the_bar(buttons, direction))),
            )
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .child(GpuiDivider::horizontal().element(theme, window)),
            )
    }

    /// [`Self::frame`] for a window whose title bar shows its name.
    pub fn titled_frame(
        &self,
        frame: WindowFrame,
        content: Div,
        toolbar: TitledToolbar,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> Div {
        self.draw(frame, content, TitleBar::Titled(toolbar), theme, strings, cx)
    }

    fn draw(
        &self,
        frame: WindowFrame,
        content: Div,
        bar: TitleBar,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> Div {
        let body = Self::body(theme);
        let direction = TextDirection::translated(strings);
        let WindowFrame::Client { .. } = frame else {
            return match bar {
                TitleBar::Empty => body,
                TitleBar::Titled(toolbar) => body.child(
                    title_row(TitleBar::Titled(toolbar), frame, None, direction)
                        .h(TITLED_BAR)
                        .px(ThemeSpace::EDGE),
                ),
            }
            .child(content);
        };

        let buttons = self.buttons(frame, false, theme, strings, cx);
        let titled = matches!(bar, TitleBar::Titled(_));
        let leading = if titled { ThemeSpace::EDGE } else { px(0.) };
        let row = title_row(bar, frame, buttons, direction);
        let caption = direction.pad(row, leading, ThemeSpace::EDGE);
        let caption = if titled { caption.h(TITLED_BAR) } else { caption.py(ThemeSpace::RELATED) };

        Self::decorated(body.child(caption).child(content), frame, theme)
    }

    fn body(theme: GpuiTheme) -> Div {
        div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(theme.surfaces().background)
    }

    /// `body` with the edges that the app draws in a window of `frame`.
    fn decorated(body: Div, frame: WindowFrame, theme: GpuiTheme) -> Div {
        let WindowFrame::Client { maximized, tiling, resizable, .. } = frame else {
            return body;
        };
        frame
            .round(body)
            .when(!maximized, |body| body.child(hairline(frame, theme)))
            .when(cfg!(target_os = "linux") && resizable && !maximized, |body| {
                body.children(resize_handles(tiling))
            })
    }

    /// Minimize, Maximize and Close, as `frame` has them, or none where the system draws the
    /// window's buttons.
    fn buttons(
        &self,
        frame: WindowFrame,
        faint: bool,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> Option<Div> {
        let WindowFrame::Client { maximized, resizable, minimizable, .. } = frame else {
            return None;
        };
        let minimize = GpuiIconButton {
            control: Control::new(
                "window-minimize",
                text!(strings, Localizable, "Minimize"),
                &self.minimize,
            )
            .enabled(minimizable),
            icon: "remove.svg",
            icon_size: GpuiThemeIcon::MEDIUM,
            help: None,
            value: None,
            look: IconButtonLook::Caption { area: WindowControlArea::Min, faint },
            theme,
        }
        .element(ButtonAction::Press, |window, _| window.minimize_window(), cx);
        let (label, icon) = if maximized {
            (text!(strings, Core, "ui.gpui.window.restore"), "content_copy.svg")
        } else {
            (text!(strings, Core, "ui.gpui.window.maximize"), "crop_square.svg")
        };
        let zoom = GpuiIconButton {
            control: Control::new("window-zoom", label, &self.zoom).enabled(resizable),
            icon,
            icon_size: GpuiThemeIcon::MEDIUM,
            help: None,
            value: None,
            look: IconButtonLook::Caption { area: WindowControlArea::Max, faint },
            theme,
        }
        .element(
            ButtonAction::Press,
            move |window, cx| {
                let action = SetWindowMaximized { maximized: !maximized };
                window.dispatch_action(Box::new(action), cx)
            },
            cx,
        );
        let close = GpuiIconButton {
            control: Control::new(
                "window-close",
                text!(strings, Localizable, "Close"),
                &self.close,
            ),
            icon: "close.svg",
            icon_size: GpuiThemeIcon::MEDIUM,
            help: None,
            value: None,
            look: IconButtonLook::Caption { area: WindowControlArea::Close, faint },
            theme,
        }
        .element(
            ButtonAction::Press,
            |window, cx| window.dispatch_action(Box::new(CloseWindow), cx),
            cx,
        );
        Some(div().flex_none().flex().gap(ThemeSpace::INLINE).children([minimize, zoom, close]))
    }
}

/// The line around a window that is not maximized. It covers the window's content and takes no
/// room from it. Deferred, so that it also covers the sheets and alerts that a window adds after
/// its frame.
fn hairline(frame: WindowFrame, theme: GpuiTheme) -> Deferred {
    deferred(
        frame
            .round(div())
            .absolute()
            .inset_0()
            .border(ThemeSpace::HAIRLINE)
            .border_color(theme.color(GpuiThemeColor::HAIRLINE)),
    )
}

/// The caption buttons at the trailing end of a bar, apart from what is before them.
fn after_the_bar(buttons: Div, direction: TextDirection) -> Div {
    direction.margin(buttons.items_center(), ThemeSpace::SECTION, px(0.))
}

fn title_row(
    bar: TitleBar,
    frame: WindowFrame,
    buttons: Option<Div>,
    direction: TextDirection,
) -> Div {
    let row = div().flex().items_stretch().flex_none();
    match bar {
        TitleBar::Empty => row.child(drag_region(frame)).children(buttons),
        // The two sides are as wide as each other until one side's content needs more, which
        // moves the middle control aside.
        TitleBar::Titled(TitledToolbar { title, center, controls }) => row
            .gap(ThemeSpace::RELATED)
            .child(drag_region(frame).flex().items_center().child(title))
            .children(center.map(|center| div().flex_none().flex().items_center().child(center)))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .items_stretch()
                    .child(drag_region(frame))
                    .child(div().flex_none().flex().items_center().child(controls))
                    .children(buttons.map(|buttons| after_the_bar(buttons, direction))),
            ),
    }
}

/// The part of a title bar that moves a window of `frame` and maximizes or restores it, where the
/// app frames the window.
fn drag_region(frame: WindowFrame) -> Div {
    let region = div().flex_1();
    let WindowFrame::Client { maximized, .. } = frame else {
        return region;
    };
    if cfg!(target_os = "windows") {
        return region.window_control_area(WindowControlArea::Drag);
    }
    region
        .on_mouse_down(MouseButton::Left, move |event, window, cx| {
            if event.click_count == 2 && window.is_resizable() {
                let action = SetWindowMaximized { maximized: !maximized };
                window.dispatch_action(Box::new(action), cx);
            } else {
                window.start_window_move();
            }
        })
        .on_mouse_down(MouseButton::Right, |event, window, _| {
            window.show_window_menu(event.position);
        })
}

#[expect(
    clippy::disallowed_methods,
    reason = "the resize handles name the window's physical edges"
)]
fn resize_handles(tiling: Tiling) -> impl Iterator<Item = Div> {
    let side = ThemeSpace::LINE;
    let top = div().top_0().left(side).right(side).h(side);
    let bottom = div().bottom_0().left(side).right(side).h(side);
    let left = div().left_0().top(side).bottom(side).w(side);
    let right = div().right_0().top(side).bottom(side).w(side);
    let corner = || div().size(side);
    [
        (!tiling.top, top, ResizeEdge::Top, CursorStyle::ResizeUpDown),
        (!tiling.bottom, bottom, ResizeEdge::Bottom, CursorStyle::ResizeUpDown),
        (!tiling.left, left, ResizeEdge::Left, CursorStyle::ResizeLeftRight),
        (!tiling.right, right, ResizeEdge::Right, CursorStyle::ResizeLeftRight),
        (
            !tiling.top && !tiling.left,
            corner().top_0().left_0(),
            ResizeEdge::TopLeft,
            CursorStyle::ResizeUpLeftDownRight,
        ),
        (
            !tiling.top && !tiling.right,
            corner().top_0().right_0(),
            ResizeEdge::TopRight,
            CursorStyle::ResizeUpRightDownLeft,
        ),
        (
            !tiling.bottom && !tiling.left,
            corner().bottom_0().left_0(),
            ResizeEdge::BottomLeft,
            CursorStyle::ResizeUpRightDownLeft,
        ),
        (
            !tiling.bottom && !tiling.right,
            corner().bottom_0().right_0(),
            ResizeEdge::BottomRight,
            CursorStyle::ResizeUpLeftDownRight,
        ),
    ]
    .into_iter()
    .filter(|(available, _, _, _)| *available)
    .map(|(_, handle, edge, cursor)| {
        handle.absolute().occlude().cursor(cursor).on_mouse_down(
            MouseButton::Left,
            move |_, window, cx| {
                window.start_window_resize(edge);
                cx.stop_propagation();
            },
        )
    })
}
