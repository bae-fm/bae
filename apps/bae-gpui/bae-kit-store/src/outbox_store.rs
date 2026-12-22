use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeError, BridgeReleaseUploadTransfer, BridgeTransfersFastValue,
    BridgeTransfersFastValueChange, BridgeUploadTransfer,
};
use gpui::{App, Context};

use crate::transfer_stream::{file_share, follow_transfer};
use crate::{
    Delivery, FastStream, LatestFeed, LatestStream, PulledValues, ScreenSubscription,
    UnansweredCount, ValueFollowing,
};

pub struct OutboxFeeds<S> {
    pub releases: Arc<S>,
    pub total: Arc<S>,
    pub files: Arc<S>,
}

pub struct OutboxStore {
    releases: LatestStream<BridgeReleaseUploadTransfer>,
    files: LatestStream<f64>,
    total: LatestStream<BridgeUploadTransfer>,
    uploads_paused: bool,
    _pause_read: ScreenSubscription,
    _releases: LatestFeed<BridgeReleaseUploadTransfer>,
    _total: LatestFeed<BridgeUploadTransfer>,
    _files: LatestFeed<f64>,
}

impl OutboxStore {
    pub fn new(
        initial_uploads_paused: bool,
        feeds: OutboxFeeds<impl FastStream<Change = BridgeTransfersFastValueChange>>,
        paused: Arc<PulledValues<bool>>,
        unanswered: &UnansweredCount,
        on_error: impl Fn(BridgeError) + 'static,
        cx: &Context<Self>,
    ) -> Self {
        let errors: Rc<dyn Fn(BridgeError)> = Rc::new(on_error);
        let release_error = errors.clone();
        let total_error = errors.clone();
        let file_error = errors.clone();
        let (releases, release_feed) = follow_transfer(
            feeds.releases,
            |value| match value {
                BridgeTransfersFastValue::ReleaseUpload { transfer } => transfer,
                other => panic!("A release upload feed delivered {other:?}"),
            },
            move |error| release_error(error),
            cx,
        );
        let (total, total_feed) = follow_transfer(
            feeds.total,
            |value| match value {
                BridgeTransfersFastValue::UploadTotal { transfer } => transfer,
                other => panic!("An upload total feed delivered {other:?}"),
            },
            move |error| total_error(error),
            cx,
        );
        let (files, file_feed) =
            follow_transfer(feeds.files, file_share, move |error| file_error(error), cx);

        let mut read = ScreenSubscription::default();
        let on_cancel = errors.clone();
        read.start_filtered(
            paused,
            unanswered,
            cx,
            move |store: &mut Self, answer| match answer {
                Ok(paused) if store.uploads_paused == paused => Delivery::Unchanged,
                Ok(paused) => {
                    store.uploads_paused = paused;
                    Delivery::Changed
                }
                Err(error) => {
                    errors(error);
                    Delivery::Unchanged
                }
            },
            move |error| on_cancel(error),
        );

        Self {
            releases,
            total,
            files,
            uploads_paused: initial_uploads_paused,
            _pause_read: read,
            _releases: release_feed,
            _total: total_feed,
            _files: file_feed,
        }
    }

    pub fn uploads_paused(&self) -> bool {
        self.uploads_paused
    }

    pub fn follow_release(
        &self,
        id: &str,
        receive: impl Fn(Option<&BridgeReleaseUploadTransfer>, &mut App) + 'static,
    ) -> (Option<BridgeReleaseUploadTransfer>, ValueFollowing<BridgeReleaseUploadTransfer>) {
        self.releases.follow(id.as_bytes().to_vec(), receive)
    }

    pub fn follow_file(
        &self,
        id: &str,
        receive: impl Fn(Option<&f64>, &mut App) + 'static,
    ) -> (Option<f64>, ValueFollowing<f64>) {
        self.files.follow(id.as_bytes().to_vec(), receive)
    }

    pub fn follow_total(
        &self,
        receive: impl Fn(Option<&BridgeUploadTransfer>, &mut App) + 'static,
    ) -> (Option<BridgeUploadTransfer>, ValueFollowing<BridgeUploadTransfer>) {
        self.total.follow(Vec::new(), receive)
    }
}
