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
    deferred, div, prelude::FluentBuilder, px, AnyElement, App, CursorStyle, Decorations, Deferred,
    Div, FocusHandle, InteractiveElement, MouseButton, ParentElement, Pixels, ResizeEdge, Styled,
    Tiling, Window, WindowControlArea,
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
    pub tabs: AnyElement,
    pub search: AnyElement,
}

/// The title bar of a window that shows its name: the name, a control in the middle, and the
/// controls before the window's buttons, which keep their width.
pub struct TitledToolbar {
    pub title: AnyElement,
    pub center: AnyElement,
    pub controls: AnyElement,
}

/// How tall the title bar of a window that shows its name is.
const TITLED_BAR: Pixels = px(52.);

/// What a window's title row shows beside the window's buttons.
enum TitleBar {
    Empty,
    Tabs(WindowToolbar),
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
        toolbar: Option<WindowToolbar>,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> Div {
        let bar = toolbar.map_or(TitleBar::Empty, TitleBar::Tabs);
        self.draw(frame, content, bar, theme, strings, cx)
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
        let body = div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(theme.surfaces().background);
        let WindowFrame::Client { maximized, tiling, resizable, minimizable } = frame else {
            return match bar {
                TitleBar::Empty => body,
                TitleBar::Tabs(toolbar) => body.child(title_row(TitleBar::Tabs(toolbar), None)),
                TitleBar::Titled(toolbar) => body.child(
                    title_row(TitleBar::Titled(toolbar), None).h(TITLED_BAR).px(ThemeSpace::EDGE),
                ),
            }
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
            value: None,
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
            value: None,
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
            value: None,
            look: IconButtonLook::Caption(WindowControlArea::Close),
            theme,
        }
        .element(
            ButtonAction::Press,
            |window, cx| window.dispatch_action(Box::new(CloseWindow), cx),
            cx,
        );
        let titled = matches!(bar, TitleBar::Titled(_));
        let padded_left = !matches!(bar, TitleBar::Empty);
        let caption = title_row(bar, Some([minimize, zoom, close]))
            .pr(ThemeSpace::EDGE)
            .when(padded_left, |caption| caption.pl(ThemeSpace::EDGE));
        let caption = if titled { caption.h(TITLED_BAR) } else { caption.py(ThemeSpace::RELATED) };

        body.child(caption)
            .child(content)
            .when(!maximized, |body| body.rounded(ThemeRadius::WINDOW).child(hairline(theme)))
            .when(cfg!(target_os = "linux") && resizable && !maximized, |body| {
                body.children(resize_handles(tiling))
            })
    }
}

/// The line around a window that is not maximized. It covers the window's content and takes no
/// room from it. Deferred, so that it also covers the sheets and alerts that a window adds after
/// its frame.
fn hairline(theme: GpuiTheme) -> Deferred {
    deferred(
        div()
            .absolute()
            .inset_0()
            .rounded(ThemeRadius::WINDOW)
            .border(ThemeSpace::HAIRLINE)
            .border_color(theme.color(GpuiThemeColor::HAIRLINE)),
    )
}

fn title_row(bar: TitleBar, buttons: Option<[AnyElement; 3]>) -> Div {
    let client = buttons.is_some();
    let row = div().flex().items_stretch().flex_none();
    let buttons =
        div().flex_none().flex().gap(ThemeSpace::INLINE).children(buttons.into_iter().flatten());
    let caption_width =
        if client { ThemeSize::HIT_TARGET * 3. + ThemeSpace::INLINE * 2. } else { px(0.) };
    match bar {
        TitleBar::Empty => row.child(drag_region(true)).child(buttons),
        TitleBar::Tabs(WindowToolbar { tabs, search }) => row
            .child(drag_region(client).min_w(caption_width))
            .child(div().flex_none().child(tabs))
            .child(
                div()
                    .flex_1()
                    .min_w(caption_width)
                    .flex()
                    .items_stretch()
                    .child(drag_region(client))
                    .child(div().flex_shrink_1().min_w_0().flex().items_center().child(search))
                    .child(buttons),
            ),
        // The two sides are as wide as each other until one side's content needs more, which
        // moves the middle control aside.
        TitleBar::Titled(TitledToolbar { title, center, controls }) => row
            .gap(ThemeSpace::RELATED)
            .child(drag_region(client).flex().items_center().child(title))
            .child(div().flex_none().flex().items_center().child(center))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .items_stretch()
                    .child(drag_region(client))
                    .child(div().flex_none().flex().items_center().child(controls))
                    .when(client, |trail| {
                        trail.child(buttons.items_center().ml(ThemeSpace::SECTION))
                    }),
            ),
    }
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
