use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::{AppHandle, BridgeError, BridgeTrackList};

pub trait TrackListReads {
    fn ids_between(
        self: &Arc<Self>,
        list: BridgeTrackList,
        anchor: String,
        target: String,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<Self>;
}

impl TrackListReads for AppHandle {
    fn ids_between(
        self: &Arc<Self>,
        list: BridgeTrackList,
        anchor: String,
        target: String,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static + use<> {
        self.clone().track_ids_between(list, anchor, target)
    }
}
