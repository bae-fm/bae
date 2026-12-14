//! How `AppHandle` runs the work behind a fast-value stream: as one of the
//! library's tasks, so closing the library ends it before the store closes.

use super::*;
use bae_bridge_shared::fast_value_stream::deliver_until;

impl AppHandle {
    /// Run `body`, a feed writing a stream, lent the open library, as
    /// the library's own work ([`deliver_until`]).
    pub(super) fn deliver_until<Fut>(
        &self,
        stop: bae_app_base::CancellationToken,
        body: impl FnOnce(&bae_app_base::OpenLibrary) -> Fut + Send + 'static,
    ) where
        Fut: std::future::Future<Output = ()> + Send + 'static,
    {
        let library = self.library.clone();
        deliver_until(&self.library, self.diagnostics.clone(), stop, async move {
            body(&library).await
        });
    }
}

#[cfg(test)]
#[path = "live_tests.rs"]
mod tests;
