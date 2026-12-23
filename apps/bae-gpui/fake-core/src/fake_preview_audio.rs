use bae_gpui_bae_kit::{BridgeError, BridgePreviewTarget};
use bae_gpui_bae_kit_services::PreviewAudio;

use crate::{OwedAnswers, RecordedCall};

#[derive(Default)]
pub struct FakePreviewAudio {
    pub line: OwedAnswers,
    pub play: Option<Result<(), BridgeError>>,
}

impl PreviewAudio for FakePreviewAudio {
    fn preview_play(&self, target: BridgePreviewTarget) -> Result<(), BridgeError> {
        let request = RecordedCall::new("preview_play", &format!("{target:?}"));
        self.line.record(&request)?;
        self.play.clone().unwrap_or_else(|| self.line.unexpected(request))
    }

    fn preview_stop(&self) {
        self.line.record_infallible("preview_stop");
    }

    fn preview_set_paused(&self, paused: bool) {
        self.line.record_infallible_with("preview_set_paused", &paused.to_string());
    }

    fn preview_seek_by_ratio(&self, ratio: f64) {
        self.line.record_infallible_with("preview_seek_by_ratio", &ratio.to_string());
    }
}
