use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, ThemeRadius, ThemeSize, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::Control,
    focus::{CloseWindow, ToggleWindowMaximized},
    ButtonAction,
};
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, CursorStyle, Decorations, Div, FocusHandle,
    InteractiveElement, MouseButton, ParentElement, ResizeEdge, Styled, Tiling, Window,
    WindowControlArea,
};

use crate::{GpuiIconButton, IconButtonLook};

#[derive(Clone, Copy)]
pub enum WindowFrame {
    Server,
    Client { maximized: bool, tiling: Tiling, resizable: bool, minimizable: bool },
}

impl WindowFrame {
    pub fn for_window(window: &Window) -> Self {
        if window.is_fullscreen() {
            return Self::Server;
        }
        let tiling = match window.window_decorations() {
            Decorations::Client { tiling } => tiling,
            Decorations::Server if cfg!(target_os = "windows") => Tiling::default(),
            Decorations::Server => return Self::Server,
        };
        Self::Client {
            maximized: window.is_maximized(),
            tiling,
            resizable: window.is_resizable(),
            minimizable: window.is_minimizable(),
        }
    }
}

/// The frame and keyboard focus for one window.
pub struct GpuiWindow {
    minimize: FocusHandle,
    zoom: FocusHandle,
    close: FocusHandle,
}

pub struct WindowToolbar {
    /// The window's name, at the left of the bar.
    pub title: Option<AnyElement>,
    pub tabs: AnyElement,
    pub search: AnyElement,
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
        toolbar: Option<WindowToolbar>,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> Div {
        let body = div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(theme.surfaces().background);
        let WindowFrame::Client { maximized, tiling, resizable, minimizable } = frame else {
            return body
                .when_some(toolbar, |body, toolbar| body.child(title_row(Some(toolbar), None)))
                .child(content);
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
            look: IconButtonLook::Caption(WindowControlArea::Min),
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
            look: IconButtonLook::Caption(WindowControlArea::Max),
            theme,
        }
        .element(
            ButtonAction::Press,
            |window, cx| window.dispatch_action(Box::new(ToggleWindowMaximized), cx),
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
            look: IconButtonLook::Caption(WindowControlArea::Close),
            theme,
        }
        .element(
            ButtonAction::Press,
            |window, cx| window.dispatch_action(Box::new(CloseWindow), cx),
            cx,
        );
        let inset =
            if maximized { ThemeSpace::EDGE } else { ThemeSpace::EDGE - ThemeSpace::HAIRLINE };
        let has_toolbar = toolbar.is_some();
        let caption = title_row(toolbar, Some([minimize, zoom, close]))
            .pr(inset)
            .when(has_toolbar, |caption| caption.pl(inset))
            .py(if maximized {
                ThemeSpace::RELATED
            } else {
                ThemeSpace::RELATED - ThemeSpace::HAIRLINE
            });

        body.when(!maximized, |body| {
            body.rounded(ThemeRadius::WINDOW)
                .border(ThemeSpace::HAIRLINE)
                .border_color(theme.color(GpuiThemeColor::HAIRLINE))
        })
        .child(caption)
        .child(content)
        .when(cfg!(target_os = "linux") && resizable && !maximized, |body| {
            body.children(resize_handles(tiling))
        })
    }
}

fn title_row(toolbar: Option<WindowToolbar>, buttons: Option<[AnyElement; 3]>) -> Div {
    let client = buttons.is_some();
    let row = div().flex().items_stretch().flex_none();
    let buttons =
        div().flex_none().flex().gap(ThemeSpace::INLINE).children(buttons.into_iter().flatten());
    let Some(WindowToolbar { title, tabs, search }) = toolbar else {
        return row.child(drag_region(true)).child(buttons);
    };
    let caption_width =
        if client { ThemeSize::HIT_TARGET * 3. + ThemeSpace::INLINE * 2. } else { gpui::px(0.) };
    let lead = drag_region(client).min_w(caption_width).flex().items_center().children(title);
    row.child(lead).child(div().flex_none().child(tabs)).child(
        div()
            .flex_1()
            .min_w(caption_width)
            .flex()
            .items_stretch()
            .child(drag_region(client))
            .child(div().flex_shrink_1().min_w_0().flex().items_center().child(search))
            .child(buttons),
    )
}

fn drag_region(client: bool) -> Div {
    let region = div().flex_1();
    if !client {
        return region;
    }
    if cfg!(target_os = "windows") {
        return region.window_control_area(WindowControlArea::Drag);
    }
    region
        .on_mouse_down(MouseButton::Left, |event, window, cx| {
            if event.click_count == 2 && window.is_resizable() {
                window.dispatch_action(Box::new(ToggleWindowMaximized), cx);
            } else {
                window.start_window_move();
            }
        })
        .on_mouse_down(MouseButton::Right, |event, window, _| {
            window.show_window_menu(event.position);
        })
}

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
            CursorStyle::ResizeUpRightDownLeft,
        ),
        (
            !tiling.top && !tiling.right,
            corner().top_0().right_0(),
            ResizeEdge::TopRight,
            CursorStyle::ResizeUpLeftDownRight,
        ),
        (
            !tiling.bottom && !tiling.left,
            corner().bottom_0().left_0(),
            ResizeEdge::BottomLeft,
            CursorStyle::ResizeUpLeftDownRight,
        ),
        (
            !tiling.bottom && !tiling.right,
            corner().bottom_0().right_0(),
            ResizeEdge::BottomRight,
            CursorStyle::ResizeUpRightDownLeft,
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
