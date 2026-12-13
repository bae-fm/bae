//! The playback commands for finding and playing on a receiver.

use std::sync::Arc;

use bae_diagnostics::CategorizedError;

use super::CodePrompt;

/// A place that asks bae to browse for receivers while it lists them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BrowsingFor {
    Picker,
    SettingsPage,
}

/// Why a request to play on a receiver ended before playback moved.
#[derive(Debug)]
pub enum CastStartError {
    /// The cast stopped before playback moved to the receiver.
    CalledOff,
    Failed(CategorizedError),
}

/// Finds receivers and connects them to playback. The composition root
/// supplies the implementation when it opens the library.
#[async_trait::async_trait]
pub trait CastOutput: Send + Sync {
    /// Browse while `asker` has a receiver list open and casting is enabled.
    fn start_discovery(self: Arc<Self>, asker: BrowsingFor);

    /// Stop browsing once no place asks for receivers.
    fn stop_discovery(&self, asker: BrowsingFor);

    /// Call off a connection in progress and return playback to this device.
    fn stop_casting(&self);

    /// Play on `device_id`, asking through `prompt` if the receiver needs a
    /// code or waits for its owner to approve the connection.
    async fn cast_to(
        &self,
        device_id: &str,
        prompt: Arc<dyn CodePrompt>,
    ) -> Result<(), CastStartError>;
}
