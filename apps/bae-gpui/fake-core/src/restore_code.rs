use std::sync::Arc;

use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_services::RestoreCodeCalls;

use crate::OwedAnswers;

pub struct FakeRestoreCode {
    line: OwedAnswers,
    answer: Result<BridgeRestoreCodeShare, BridgeError>,
}

impl FakeRestoreCode {
    pub fn new(line: OwedAnswers, answer: Result<BridgeRestoreCodeShare, BridgeError>) -> Self {
        Self { line, answer }
    }
}

impl RestoreCodeCalls for FakeRestoreCode {
    async fn generate_restore_code(self: Arc<Self>) -> Result<BridgeRestoreCodeShare, BridgeError> {
        self.line.call("generate_restore_code", "", || self.answer.clone()).await
    }
}
