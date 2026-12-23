use std::sync::Arc;

use bae_gpui_bae_kit::{
    AirPlayCodePromptCallback, BridgeAirPlayCodeAnswer, BridgeAirPlayCodeRefused,
    BridgeAirPlayCodeRequest, BridgeBrowsingFor, BridgeCastTranscodeFormat, BridgeError,
};
use bae_gpui_bae_kit_services::Cast;

use crate::OwedAnswers;

#[derive(Default)]
pub struct FakeCast {
    pub line: OwedAnswers,
    pub owner_decides: bool,
    pub expects_code: Option<(BridgeAirPlayCodeRequest, String)>,
    /// Why the receiver refuses the first code, after which it asks for it again. It checks each
    /// code in a `receiver_checks` call, which a test holds to keep the code out.
    pub refuses_first: Option<BridgeAirPlayCodeRefused>,
    /// How a cast ends.
    pub outcome: Option<Result<(), BridgeError>>,
    /// What a write of a casting setting answers.
    pub write: Option<Result<(), BridgeError>>,
}

impl Cast for FakeCast {
    fn start_discovery(&self, asker: BridgeBrowsingFor) {
        self.line.record_infallible_with("start_discovery", &format!("{asker:?}"));
    }

    fn stop_discovery(&self, asker: BridgeBrowsingFor) {
        self.line.record_infallible_with("stop_discovery", &format!("{asker:?}"));
    }

    async fn cast_to(
        self: Arc<Self>,
        device_id: String,
        prompt: Box<dyn AirPlayCodePromptCallback>,
    ) -> Result<(), BridgeError> {
        self.line.call("cast_to", &device_id, || Ok(())).await?;
        if self.owner_decides {
            prompt.owner_deciding(true).await;
            self.line.call("receiver_decision", &device_id, || Ok(())).await?;
            prompt.owner_deciding(false).await;
        }
        if let Some((request, expected)) = &self.expects_code {
            let mut ask = *request;
            let mut refusal = self.refuses_first;
            loop {
                match prompt.code(ask).await {
                    BridgeAirPlayCodeAnswer::Entered { code } => assert_eq!(&code, expected),
                    BridgeAirPlayCodeAnswer::Cancelled => return Err(BridgeError::Cancelled),
                }
                if self.refuses_first.is_some() {
                    self.line.call("receiver_checks", &device_id, || Ok(())).await?;
                }
                let Some(refused) = refusal.take() else { break };
                ask.last_try = Some(refused);
            }
        }
        self.line.write_answer("cast_answer", &device_id, &self.outcome).await
    }

    fn stop_casting(&self) {
        self.line.record_infallible("stop_casting");
    }

    async fn set_enabled(self: Arc<Self>, enabled: bool) -> Result<(), BridgeError> {
        self.line.write_answer("set_enabled", &enabled.to_string(), &self.write).await
    }

    async fn set_transcode_format(
        self: Arc<Self>,
        format: BridgeCastTranscodeFormat,
    ) -> Result<(), BridgeError> {
        let arguments = format!("{format:?}");
        self.line.write_answer("set_transcode_format", &arguments, &self.write).await
    }
}
