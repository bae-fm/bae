//! The app's sheet that a cast asks for an AirPlay receiver's code through.

use bae_playback::renderer::{CodeAnswer, CodePrompt, CodeRequest};
use bae_util::task_failure::Bug;

use crate::types::{BridgeAirPlayCodeAnswer, BridgeAirPlayCodeRequest};

/// The app's sheet that asks for a receiver's code, and the line that says a
/// receiver's owner is deciding. Each `code` call shows `request` and answers
/// with the code the person entered or a cancellation. The sheet keeps what they typed between
/// calls. Cancelling the foreign future, which a cast
/// that ends while the call waits does, closes the sheet.
#[uniffi::export(callback_interface)]
#[async_trait::async_trait]
pub trait AirPlayCodePromptCallback: Send + Sync {
    async fn code(&self, request: BridgeAirPlayCodeRequest) -> BridgeAirPlayCodeAnswer;

    /// The receiver holds the cast while its owner decides whether to accept
    /// bae (`true`), or has answered (`false`). Cancelling the foreign future
    /// is harmless.
    async fn owner_deciding(&self, deciding: bool);
}

/// The app's sheet, as the cast asks it.
pub(crate) struct NativeCodePrompt {
    callback: Box<dyn AirPlayCodePromptCallback>,
    /// Where a throw from the sheet is reported.
    diagnostics: bae_diagnostics::Diagnostics,
}

impl NativeCodePrompt {
    pub(crate) fn new(
        callback: Box<dyn AirPlayCodePromptCallback>,
        diagnostics: bae_diagnostics::Diagnostics,
    ) -> Self {
        Self { callback, diagnostics }
    }
}

#[async_trait::async_trait]
impl CodePrompt for NativeCodePrompt {
    async fn code(&self, request: CodeRequest) -> Result<CodeAnswer, Bug> {
        bae_bridge_shared::host_calls::host_call_async(
            |bug| self.diagnostics.panicked(bug),
            "ask for an AirPlay receiver's code",
            self.callback.code(BridgeAirPlayCodeRequest::from_core(request)),
        )
        .await
        .map(BridgeAirPlayCodeAnswer::into_core)
    }

    async fn owner_deciding(&self, deciding: bool) -> Result<(), Bug> {
        bae_bridge_shared::host_calls::host_call_async(
            |bug| self.diagnostics.panicked(bug),
            "tell that an AirPlay receiver's owner is deciding",
            self.callback.owner_deciding(deciding),
        )
        .await
    }
}

#[cfg(test)]
#[path = "airplay_prompt_tests.rs"]
mod tests;
