use ashpd::{
    desktop::{open_uri::OpenFileRequest, ResponseError},
    Uri,
};
use gpui::{App, Task, Window};
use url::Url;

use super::WebLinkError;
use crate::portal_owner::portal_owner;

pub(super) fn open(url: Url, window: &mut Window, cx: &mut App) -> Task<Result<(), WebLinkError>> {
    let owner = portal_owner(window);
    cx.spawn(async move |_| {
        let owner = owner.identifier().await;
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
