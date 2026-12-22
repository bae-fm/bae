use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeDownloadCounts, BridgeDownloadTransferProgress, BridgeError,
    BridgeMoveToThisDeviceProgress, BridgeTransfersFastValue, BridgeTransfersFastValueChange,
};
use gpui::{App, Context};

use crate::transfer_stream::{file_share, follow_transfer};
use crate::{
    Delivery, FastStream, LatestFeed, LatestStream, PulledValues, ScreenSubscription,
    UnansweredCount, ValueFollowing,
};

pub struct DownloadFeeds<S> {
    pub releases: Arc<S>,
    pub files: Arc<S>,
    pub move_releases: Arc<S>,
    pub move_files: Arc<S>,
}

pub struct DownloadStore {
    releases: LatestStream<BridgeDownloadTransferProgress>,
    files: LatestStream<f64>,
    move_releases: LatestStream<BridgeMoveToThisDeviceProgress>,
    move_files: LatestStream<f64>,
    counts: Option<BridgeDownloadCounts>,
    _counts_read: ScreenSubscription,
    _releases: LatestFeed<BridgeDownloadTransferProgress>,
    _files: LatestFeed<f64>,
    _move_releases: LatestFeed<BridgeMoveToThisDeviceProgress>,
    _move_files: LatestFeed<f64>,
}

impl DownloadStore {
    pub fn new(
        feeds: DownloadFeeds<impl FastStream<Change = BridgeTransfersFastValueChange>>,
        counts: Arc<PulledValues<BridgeDownloadCounts>>,
        unanswered: &UnansweredCount,
        on_error: impl Fn(BridgeError) + 'static,
        cx: &Context<Self>,
    ) -> Self {
        let errors: Rc<dyn Fn(BridgeError)> = Rc::new(on_error);
        let pin_error = errors.clone();
        let file_error = errors.clone();
        let move_error = errors.clone();
        let move_file_error = errors.clone();
        let (releases, release_feed) = follow_transfer(
            feeds.releases,
            |value| match value {
                BridgeTransfersFastValue::Download { progress } => progress,
                other => panic!("A download feed delivered {other:?}"),
            },
            move |error| pin_error(error),
            cx,
        );
        let (files, file_feed) =
            follow_transfer(feeds.files, file_share, move |error| file_error(error), cx);
        let (move_releases, move_feed) = follow_transfer(
            feeds.move_releases,
            |value| match value {
                BridgeTransfersFastValue::MoveToThisDevice { progress } => progress,
                other => panic!("A move feed delivered {other:?}"),
            },
            move |error| move_error(error),
            cx,
        );
        let (move_files, move_file_feed) =
            follow_transfer(feeds.move_files, file_share, move |error| move_file_error(error), cx);

        let mut read = ScreenSubscription::default();
        let on_cancel = errors.clone();
        read.start_filtered(
            counts,
            unanswered,
            cx,
            move |store: &mut Self, answer| match answer {
                Ok(counts) if store.counts.as_ref() == Some(&counts) => Delivery::Unchanged,
                Ok(counts) => {
                    store.counts = Some(counts);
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
            files,
            move_releases,
            move_files,
            counts: None,
            _counts_read: read,
            _releases: release_feed,
            _files: file_feed,
            _move_releases: move_feed,
            _move_files: move_file_feed,
        }
    }

    pub fn follow_release(
        &self,
        id: &str,
        receive: impl Fn(Option<&BridgeDownloadTransferProgress>, &mut App) + 'static,
    ) -> (Option<BridgeDownloadTransferProgress>, ValueFollowing<BridgeDownloadTransferProgress>)
    {
        self.releases.follow(id.as_bytes().to_vec(), receive)
    }

    pub fn follow_file(
        &self,
        id: &str,
        receive: impl Fn(Option<&f64>, &mut App) + 'static,
    ) -> (Option<f64>, ValueFollowing<f64>) {
        self.files.follow(id.as_bytes().to_vec(), receive)
    }

    pub fn follow_move_release(
        &self,
        id: &str,
        receive: impl Fn(Option<&BridgeMoveToThisDeviceProgress>, &mut App) + 'static,
    ) -> (Option<BridgeMoveToThisDeviceProgress>, ValueFollowing<BridgeMoveToThisDeviceProgress>)
    {
        self.move_releases.follow(id.as_bytes().to_vec(), receive)
    }

    pub fn follow_move_file(
        &self,
        id: &str,
        receive: impl Fn(Option<&f64>, &mut App) + 'static,
    ) -> (Option<f64>, ValueFollowing<f64>) {
        self.move_files.follow(id.as_bytes().to_vec(), receive)
    }

    pub fn counts(&self) -> Option<&BridgeDownloadCounts> {
        self.counts.as_ref()
    }
}
