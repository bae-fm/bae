use std::io;

use gpui::{bounds, point, px, size, App, Bounds, DisplayId, Pixels, Window};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use x11rb::{
    connection::Connection,
    protocol::{
        randr::{Connection as OutputConnection, ConnectionExt as _},
        xproto::{
            Atom, AtomEnum, ClientMessageEvent, ConnectionExt as _, EventMask, MapState, Screen,
            Window as XWindow,
        },
    },
    rust_connection::RustConnection,
    CURRENT_TIME,
};

use super::{valid_size, Display, WindowPlacementError};

fn connect(cx: &App) -> io::Result<(RustConnection, usize)> {
    let environment = cx.graphical_environment();
    let name = environment.as_ref().and_then(|environment| environment.x11_display.as_ref());
    let name = name
        .map(|name| name.to_str().ok_or_else(|| io::Error::other("Invalid X11 display name")))
        .transpose()?;
    x11rb::connect(name).map_err(io::Error::other)
}

fn screen(connection: &RustConnection, index: usize) -> io::Result<&Screen> {
    connection
        .setup()
        .roots
        .get(index)
        .ok_or_else(|| io::Error::other("X11 did not report the display's screen"))
}

fn bounds_in_points(x: i32, y: i32, width: u32, height: u32, scale: f32) -> Bounds<Pixels> {
    bounds(
        point(px(x as f32 / scale), px(y as f32 / scale)),
        size(px(width as f32 / scale), px(height as f32 / scale)),
    )
}

pub(super) fn displays(
    cx: &App,
    on_window: Option<&Window>,
) -> Result<Vec<Display>, WindowPlacementError> {
    let load = || -> io::Result<_> {
        let (connection, index) = connect(cx)?;
        let screen = screen(&connection, index)?;
        let (root, id) = (screen.root, DisplayId::new(index as u64));
        let scale = on_window
            .map(Window::scale_factor)
            .or_else(|| {
                cx.displays().into_iter().find(|display| display.id() == id).map(|display| {
                    f32::from(screen.width_in_pixels) / display.bounds().size.width.as_f32()
                })
            })
            .ok_or_else(|| io::Error::other("X11 did not report the display scale"))?;

        let resources = connection
            .randr_get_screen_resources_current(root)
            .map_err(io::Error::other)?
            .reply()
            .map_err(io::Error::other)?;
        let primary = connection
            .randr_get_output_primary(root)
            .map_err(io::Error::other)?
            .reply()
            .map_err(io::Error::other)?
            .output;
        let work = work_area(&connection, root, scale)?;
        let mut displays = Vec::new();
        for output in resources.outputs {
            let info = connection
                .randr_get_output_info(output, resources.config_timestamp)
                .map_err(io::Error::other)?
                .reply()
                .map_err(io::Error::other)?;
            if info.connection != OutputConnection::CONNECTED || info.crtc == 0 {
                continue;
            }
            let crtc = connection
                .randr_get_crtc_info(info.crtc, CURRENT_TIME)
                .map_err(io::Error::other)?
                .reply()
                .map_err(io::Error::other)?;
            let area = bounds_in_points(
                i32::from(crtc.x),
                i32::from(crtc.y),
                u32::from(crtc.width),
                u32::from(crtc.height),
                scale,
            );
            if valid_size(area.size) {
                let usable = work
                    .map(|work| work.intersect(&area))
                    .filter(|room| valid_size(room.size))
                    .unwrap_or(area);
                displays.push(Display {
                    key: output_key(index, info.name),
                    area,
                    usable,
                    gpui_id: Some(id),
                    primary: output == primary,
                });
            }
        }
        Ok(displays)
    };
    load().map_err(WindowPlacementError::Desktop)
}

/// The key that a saved placement names the output of screen `screen` by, none when the output's
/// name is empty or not UTF-8.
pub(super) fn output_key(screen: usize, name: Vec<u8>) -> Option<String> {
    match String::from_utf8(name) {
        Ok(name) if !name.is_empty() => Some(format!("x11:{screen}:{name}")),
        Ok(_) => {
            tracing::warn!(
                screen,
                "An X11 output has an empty name, so no saved window placement can name it"
            );
            None
        }
        Err(error) => {
            tracing::warn!(
                screen,
                name = ?String::from_utf8_lossy(error.as_bytes()),
                error = %error.utf8_error(),
                "An X11 output's name is not UTF-8, so no saved window placement can name it"
            );
            None
        }
    }
}

fn atom(connection: &RustConnection, name: &[u8]) -> io::Result<Option<Atom>> {
    let atom = connection
        .intern_atom(true, name)
        .map_err(io::Error::other)?
        .reply()
        .map_err(io::Error::other)?
        .atom;
    Ok((atom != 0).then_some(atom))
}

fn work_area(
    connection: &RustConnection,
    root: XWindow,
    scale: f32,
) -> io::Result<Option<Bounds<Pixels>>> {
    let Some(current_desktop) = atom(connection, b"_NET_CURRENT_DESKTOP")? else {
        return Ok(None);
    };
    let Some(work_area) = atom(connection, b"_NET_WORKAREA")? else {
        return Ok(None);
    };
    let desktop = connection
        .get_property(false, root, current_desktop, AtomEnum::CARDINAL, 0, 1)
        .map_err(io::Error::other)?
        .reply()
        .map_err(io::Error::other)?;
    let Some(offset) = desktop
        .value32()
        .and_then(|mut values| values.next())
        .and_then(|index| index.checked_mul(4))
    else {
        return Ok(None);
    };
    let work = connection
        .get_property(false, root, work_area, AtomEnum::CARDINAL, offset, 4)
        .map_err(io::Error::other)?
        .reply()
        .map_err(io::Error::other)?;
    Ok(work.value32().and_then(|values| match values.collect::<Vec<_>>().as_slice() {
        [x, y, width, height] => {
            Some(bounds_in_points(*x as i32, *y as i32, *width, *height, scale))
        }
        _ => None,
    }))
}

fn window_id(window: &Window) -> io::Result<XWindow> {
    let raw = HasWindowHandle::window_handle(window).map_err(io::Error::other)?.as_raw();
    let RawWindowHandle::Xcb(handle) = raw else {
        return Err(io::Error::other("The window has no X11 handle"));
    };
    Ok(handle.window.get())
}

/// Asks the window manager to maximize `window` both ways, or to restore it, as `maximized` says.
pub(super) fn set_maximized(
    cx: &App,
    window: &Window,
    maximized: bool,
) -> Result<(), WindowPlacementError> {
    let ask = || -> io::Result<_> {
        let id = window_id(window)?;
        let (connection, _) = connect(cx)?;
        let root = connection
            .get_geometry(id)
            .map_err(io::Error::other)?
            .reply()
            .map_err(io::Error::other)?
            .root;
        let named = |name: &[u8]| {
            atom(&connection, name)?
                .ok_or_else(|| io::Error::other("The X11 window manager does not maximize windows"))
        };
        // The window manager's specification numbers removing a state 0 and adding it 1, and
        // names an application as the source of its request 1.
        let message = ClientMessageEvent::new(
            32,
            id,
            named(b"_NET_WM_STATE")?,
            [
                u32::from(maximized),
                named(b"_NET_WM_STATE_MAXIMIZED_VERT")?,
                named(b"_NET_WM_STATE_MAXIMIZED_HORZ")?,
                1,
                0,
            ],
        );
        let sent = connection
            .send_event(
                false,
                root,
                EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
                message,
            )
            .map_err(io::Error::other)?
            .check();
        sent.map_err(io::Error::other)
    };
    ask().map_err(WindowPlacementError::Desktop)
}

pub(super) fn window_bounds(
    cx: &App,
    window: &Window,
) -> Result<Option<Bounds<Pixels>>, WindowPlacementError> {
    let load = || -> io::Result<_> {
        let id = window_id(window)?;
        let (connection, _) = connect(cx)?;
        let attributes = connection
            .get_window_attributes(id)
            .map_err(io::Error::other)?
            .reply()
            .map_err(io::Error::other)?;
        if attributes.map_state != MapState::VIEWABLE {
            return Ok(None);
        }
        let frame = connection
            .get_geometry(id)
            .map_err(io::Error::other)?
            .reply()
            .map_err(io::Error::other)?;
        let origin = connection
            .translate_coordinates(id, frame.root, 0, 0)
            .map_err(io::Error::other)?
            .reply()
            .map_err(io::Error::other)?;
        Ok(Some(bounds_in_points(
            i32::from(origin.dst_x),
            i32::from(origin.dst_y),
            u32::from(frame.width),
            u32::from(frame.height),
            window.scale_factor(),
        )))
    };
    load().map_err(WindowPlacementError::Desktop)
}
