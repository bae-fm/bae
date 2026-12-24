//! The open library's close, which a quit, a window's close and a switch share.

use bae_gpui_bae_kit::BridgeError;
use futures_util::{future::Shared, FutureExt};
use gpui::Task;

/// A library's close as each request that waits for it sees it.
pub(super) type LibraryShutdown = Shared<Task<Result<(), BridgeError>>>;

/// The close that runs now. A library moves into its close, so no second close of it can start:
/// a request that comes meanwhile waits for this one, and gets its result.
#[derive(Default)]
pub(super) struct LibraryShutdownCoordinator {
    latest: Option<LibraryShutdown>,
}

impl LibraryShutdownCoordinator {
    pub(super) fn begin(&mut self, close: Task<Result<(), BridgeError>>) -> LibraryShutdown {
        let close = close.shared();
        self.latest = Some(close.clone());
        close
    }

    /// The close that has given no result yet.
    pub(super) fn pending(&self) -> Option<LibraryShutdown> {
        self.latest.as_ref().filter(|close| close.peek().is_none()).cloned()
    }
}
