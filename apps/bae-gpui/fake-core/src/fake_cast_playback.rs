use bae_gpui_bae_kit::{
    AirPlayCodePromptCallback, BridgeAirPlayCodeAnswer, BridgeAirPlayCodeRequest, BridgeError,
};

use crate::OwedAnswers;

pub struct FakeCastPlayback {
    pub line: OwedAnswers,
    pub owner_decides: bool,
    pub expects_code: Option<(BridgeAirPlayCodeRequest, String)>,
    pub outcome: Result<(), BridgeError>,
}

impl FakeCastPlayback {
    pub async fn cast_to(
        self,
        receiver: String,
        prompt: Box<dyn AirPlayCodePromptCallback>,
    ) -> Result<(), BridgeError> {
        self.line.call("cast_to", &receiver, || Ok(())).await?;
        if self.owner_decides {
            prompt.owner_deciding(true).await;
            self.line.call("receiver_decision", &receiver, || Ok(())).await?;
            prompt.owner_deciding(false).await;
        }
        if let Some((request, expected)) = self.expects_code {
            match prompt.code(request).await {
                BridgeAirPlayCodeAnswer::Entered { code } => assert_eq!(code, expected),
                BridgeAirPlayCodeAnswer::Cancelled => return Err(BridgeError::Cancelled),
            }
        }
        self.line.call("cast_answer", &receiver, || self.outcome).await
    }
}
