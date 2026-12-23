use ashpd::{
    desktop::{open_uri::OpenFileRequest, ResponseError},
    Uri, WindowIdentifier,
};
use gpui::{App, Task, Window};
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use url::Url;

use super::WebLinkError;

pub(super) fn open(url: Url, window: &mut Window, cx: &mut App) -> Task<Result<(), WebLinkError>> {
    // Without its handles the window cannot own the browser's chooser, which the
    // portal allows.
    let owner = match (HasWindowHandle::window_handle(window), window.display_handle()) {
        (Ok(window), Ok(display)) => Some((window.as_raw(), display.as_raw())),
        (Err(error), _) | (_, Err(error)) => {
            tracing::warn!("The browser chooser opens with no owner window: {error}");
            None
        }
    };
    cx.spawn(async move |_| {
        // A compositor that cannot export the window gives no identifier.
        let owner = match owner {
            Some((window, display)) => {
                WindowIdentifier::from_raw_handle(&window, Some(&display)).await
            }
            None => None,
        };
        let failed = |error: &dyn std::fmt::Display| {
            tracing::warn!("The portal could not open a web page: {error}");
            WebLinkError::Failed
        };
        let address = Uri::parse(url.as_str()).map_err(|error| failed(&error))?;
        let request = OpenFileRequest::default().identifier(owner).send_uri(&address).await;
        match request.and_then(|request| request.response()) {
            // The person closed the browser chooser.
            Ok(())
            | Err(
                ashpd::Error::Response(ResponseError::Cancelled)
                | ashpd::Error::Portal(ashpd::PortalError::Cancelled(_)),
            ) => Ok(()),
            Err(error) => Err(failed(&error)),
        }
    })
}
