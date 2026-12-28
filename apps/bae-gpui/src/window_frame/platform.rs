use gpui::{App, Bounds, DisplayId, Pixels, PlatformDisplay, Window, WindowBounds};

use super::{
    placement::{valid_size, Display},
    WindowPlacementError,
};

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "linux")]
mod x11;

pub(super) fn displays(
    cx: &App,
    on_window: Option<&Window>,
) -> Result<Vec<Display>, WindowPlacementError> {
    #[cfg(target_os = "linux")]
    if cx.compositor_name() == "X11" {
        return x11::displays(cx, on_window);
    }
    #[cfg(not(target_os = "linux"))]
    let _preferred = on_window;
    Ok(gpui_displays(cx))
}

pub(super) fn gpui_displays(cx: &App) -> Vec<Display> {
    let primary = cx.primary_display().map(|display| display.id());
    cx.displays()
        .into_iter()
        .filter_map(|display| gpui_display(display.as_ref(), primary))
        .collect()
}

fn gpui_display(display: &dyn PlatformDisplay, primary: Option<DisplayId>) -> Option<Display> {
    let area = display.bounds();
    let usable = display.visible_bounds().intersect(&area);
    valid_size(area.size).then(|| Display {
        key: display_key(display.id(), display.uuid()),
        area,
        usable: if valid_size(usable.size) { usable } else { area },
        gpui_id: Some(display.id()),
        primary: primary == Some(display.id()),
    })
}

/// The key that a saved placement names the display by, none when the system gives it no UUID.
fn display_key(
    id: DisplayId,
    uuid: Result<impl ToString, impl std::fmt::Display>,
) -> Option<String> {
    match uuid {
        Ok(uuid) => Some(uuid.to_string()),
        Err(error) => {
            tracing::warn!(
                ?id,
                %error,
                "The system gave a display no UUID, so no saved window placement can name it"
            );
            None
        }
    }
}

pub(super) fn find_display<'a>(
    cx: &App,
    displays: &'a [Display],
    window: &Window,
    frame: Bounds<Pixels>,
) -> Option<&'a Display> {
    if cx.compositor_name() == "X11" {
        return Display::most_overlapped(displays, frame);
    }
    let id = window.display(cx)?.id();
    displays.iter().find(|display| display.gpui_id == Some(id))
}

pub(super) fn normal_bounds(
    window: &Window,
    #[cfg_attr(
        not(target_os = "linux"),
        expect(unused_variables, reason = "Linux selects its display server through GPUI")
    )]
    cx: &App,
) -> Result<Option<Bounds<Pixels>>, WindowPlacementError> {
    if !window.is_visible() || window.is_fullscreen() || window.is_maximized() {
        return Ok(None);
    }
    let WindowBounds::Windowed(_frame) = window.inner_window_bounds() else {
        return Ok(None);
    };
    #[cfg(target_os = "windows")]
    {
        // GetWindowPlacement returns a workspace-relative position on Windows.
        // GPUI reports a minimized window as hidden, which returned above.
        Ok(Some(window.bounds()))
    }
    #[cfg(target_os = "linux")]
    if cx.compositor_name() == "X11" {
        return x11::window_bounds(cx, window);
    }
    #[cfg(not(target_os = "windows"))]
    {
        Ok(Some(_frame))
    }
}

pub(super) fn set_maximized(
    window: &Window,
    maximized: bool,
    #[cfg_attr(
        not(target_os = "linux"),
        expect(unused_variables, reason = "Linux selects its display server through GPUI")
    )]
    cx: &App,
) -> Result<(), WindowPlacementError> {
    // GPUI's zoom toggles an X11 window, which a second request sent before the window manager
    // answered the first would undo, so X11 takes the state itself.
    #[cfg(target_os = "linux")]
    if cx.compositor_name() == "X11" {
        return x11::set_maximized(cx, window, maximized);
    }
    if window.is_maximized() != maximized {
        #[cfg(target_os = "windows")]
        if !maximized {
            return windows::restore(window);
        }
        window.zoom_window();
    }
    Ok(())
}

#[cfg(test)]
mod tests;
