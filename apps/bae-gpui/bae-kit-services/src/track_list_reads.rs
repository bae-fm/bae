use std::future::Future;

use bae_gpui_bae_kit::{
    AppHandle, BridgeError, BridgeSortCriterion, BridgeTrackChoice, BridgeTrackList,
};

use super::Library;

pub trait TrackListReads {
    fn track_ids_between(
        &self,
        list: BridgeTrackList,
        anchor: String,
        target: String,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<Self>;

    fn picked_tracks_in_order(
        &self,
        list: BridgeTrackList,
        tracks: Vec<String>,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<Self>;

    fn track_ids_of_choices(
        &self,
        choices: Vec<BridgeTrackChoice>,
        sort: Vec<BridgeSortCriterion>,
        grouped: bool,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<Self>;
}

impl TrackListReads for Library<AppHandle> {
    fn track_ids_between(
        &self,
        list: BridgeTrackList,
        anchor: String,
        target: String,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<> {
        self.handle.clone().track_ids_between(list, anchor, target)
    }

    fn picked_tracks_in_order(
        &self,
        list: BridgeTrackList,
        tracks: Vec<String>,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<> {
        Library::picked_tracks_in_order(self, list, tracks)
    }

    fn track_ids_of_choices(
        &self,
        choices: Vec<BridgeTrackChoice>,
        sort: Vec<BridgeSortCriterion>,
        grouped: bool,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<> {
        Library::track_ids_of_choices(self, choices, sort, grouped)
    }
}
