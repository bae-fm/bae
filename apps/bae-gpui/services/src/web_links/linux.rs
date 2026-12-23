use ashpd::{
    desktop::{open_uri::OpenFileRequest, ResponseError},
    Uri, WindowIdentifier,
};
use gpui::{App, Task, Window};
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use url::Url;

use super::WebLinkError;

pub(super) fn open(url: Url, window: &mut Window, cx: &mut App) -> Task<Result<(), WebLinkError>> {
    // A compositor that cannot export the window leaves the browser's chooser
    // without an owner, which the portal allows.
    let owner = HasWindowHandle::window_handle(window)
        .ok()
        .zip(window.display_handle().ok())
        .map(|(window, display)| (window.as_raw(), display.as_raw()));
    cx.spawn(async move |_| {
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
