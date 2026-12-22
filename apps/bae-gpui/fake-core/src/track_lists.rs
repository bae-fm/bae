use std::future::Future;

use bae_gpui_bae_kit::{BridgeError, BridgeSortCriterion, BridgeTrackChoice, BridgeTrackList};
use bae_gpui_bae_kit_services::TrackListReads;

use crate::OwedAnswers;

pub struct FakeTrackLists {
    pub line: OwedAnswers,
    pub range: Result<Vec<String>, BridgeError>,
    pub ordered: Result<Vec<String>, BridgeError>,
    pub resolved: Result<Vec<String>, BridgeError>,
}

impl TrackListReads for FakeTrackLists {
    fn track_ids_between(
        &self,
        list: BridgeTrackList,
        anchor: String,
        target: String,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<> {
        let line = self.line.clone();
        let result = self.range.clone();
        async move {
            line.call("track_ids_between", &format!("{list:?}, {anchor}, {target}"), || result)
                .await
        }
    }

    fn picked_tracks_in_order(
        &self,
        list: BridgeTrackList,
        tracks: Vec<String>,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<> {
        let line = self.line.clone();
        let result = self.ordered.clone();
        async move {
            line.call("picked_tracks_in_order", &format!("{list:?}, {tracks:?}"), || result).await
        }
    }

    fn track_ids_of_choices(
        &self,
        choices: Vec<BridgeTrackChoice>,
        sort: Vec<BridgeSortCriterion>,
        grouped: bool,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<> {
        let line = self.line.clone();
        let result = self.resolved.clone();
        async move {
            line.call("track_ids_of_choices", &format!("{choices:?}, {sort:?}, {grouped}"), || {
                result
            })
            .await
        }
    }
}
