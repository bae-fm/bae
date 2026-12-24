use std::sync::Arc;

use bae_gpui_bae_kit::{
    AirPlayCodePromptCallback, BridgeAirPlayCodeAnswer, BridgeAirPlayCodeRefused,
    BridgeAirPlayCodeRequest, BridgeBrowsingFor, BridgeCastTranscodeFormat, BridgeError,
};
use bae_gpui_bae_kit_services::Cast;

use crate::{host::FakeSettings, OwedAnswers};

/// A code the receiver asks for.
pub struct FakeCode {
    pub request: BridgeAirPlayCodeRequest,
    /// What the person is to enter.
    pub entered: String,
    /// Why the receiver refuses the first code entered, after which it asks again. It checks each
    /// code in a `receiver_checks` call, which a test holds to keep the code out.
    pub refuses_first: Option<BridgeAirPlayCodeRefused>,
}

#[derive(Default)]
pub struct FakeCast {
    pub line: OwedAnswers,
    pub owner_decides: bool,
    /// The codes the receiver asks for while a cast connects, in order.
    pub expects_codes: Vec<FakeCode>,
    /// How a cast ends.
    pub outcome: Option<Result<(), BridgeError>>,
    /// What a write of a casting setting does. A test that gives none fails on such a write.
    pub setting_writes: Option<FakeCastSettingWrites>,
}

/// What a write of a casting setting does.
pub enum FakeCastSettingWrites {
    /// Changes the open library's settings, so that the settings read answers with the write.
    Library(Arc<FakeSettings>),
    /// Answers this.
    Answer(Result<(), BridgeError>),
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
        for asked in &self.expects_codes {
            let mut ask = asked.request;
            let mut refusal = asked.refuses_first;
            loop {
                match prompt.code(ask).await {
                    BridgeAirPlayCodeAnswer::Entered { code } => assert_eq!(code, asked.entered),
                    BridgeAirPlayCodeAnswer::Cancelled => return Err(BridgeError::Cancelled),
                }
                if asked.refuses_first.is_some() {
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
        let answer = match &self.setting_writes {
            Some(FakeCastSettingWrites::Library(settings)) => {
                return settings.config.set_cast_enabled(enabled).await
            }
            Some(FakeCastSettingWrites::Answer(answer)) => Some(answer.clone()),
            None => None,
        };
        self.line.write_answer("set_enabled", &enabled.to_string(), &answer).await
    }

    async fn set_transcode_format(
        self: Arc<Self>,
        format: BridgeCastTranscodeFormat,
    ) -> Result<(), BridgeError> {
        let answer = match &self.setting_writes {
            Some(FakeCastSettingWrites::Library(settings)) => {
                return settings.config.set_cast_transcode_format(format).await
            }
            Some(FakeCastSettingWrites::Answer(answer)) => Some(answer.clone()),
            None => None,
        };
        self.line.write_answer("set_transcode_format", &format!("{format:?}"), &answer).await
    }
}
