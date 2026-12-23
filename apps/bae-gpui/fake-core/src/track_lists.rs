use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::{BridgeError, BridgeTrackList};
use bae_gpui_bae_kit_services::TrackListReads;

use crate::OwedAnswers;

pub struct FakeTrackLists {
    pub line: OwedAnswers,
    pub range: Option<Result<Vec<String>, BridgeError>>,
}

impl FakeTrackLists {
    /// The same answers, over `line`.
    pub(super) fn for_session(&self, line: OwedAnswers) -> Arc<Self> {
        Arc::new(Self { line, range: self.range.clone() })
    }
}

impl TrackListReads for FakeTrackLists {
    fn ids_between(
        self: &Arc<Self>,
        list: BridgeTrackList,
        anchor: String,
        target: String,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<> {
        let line = self.line.clone();
        let result = self.range.clone();
        async move {
            line.answer("ids_between", &format!("{list:?}, {anchor}, {target}"), &result).await
        }
    }
}
