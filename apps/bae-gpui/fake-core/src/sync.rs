use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeDownloadQueueActivity, BridgeFastValueChange, BridgeSyncIndicator, BridgeSyncShown,
    BridgeSyncStatusSnapshot, BridgeSyncStatusWord, BridgeSyncTone, BridgeSyncing,
    BridgeUploadQueueActivity,
};
use bae_gpui_bae_kit_services::SyncSubscriptions;
use bae_gpui_bae_kit_store::PulledValues;

use crate::{FakeStream, OwedAnswers, PullQueue};

pub struct FakeSync {
    pub status: Arc<PullQueue<BridgeSyncStatusSnapshot>>,
    pub indicator: Arc<PullQueue<BridgeSyncIndicator>>,
    pub syncing: Arc<PullQueue<BridgeSyncing>>,
    pub uploading: Arc<PullQueue<Option<BridgeUploadQueueActivity>>>,
    pub pinning: Arc<PullQueue<Option<BridgeDownloadQueueActivity>>>,
    pub moving: Arc<PullQueue<Option<BridgeDownloadQueueActivity>>>,
    pub bars: Arc<FakeStream<BridgeFastValueChange>>,
}

impl FakeSync {
    pub fn open(line: &OwedAnswers) -> Self {
        let status = PullQueue::new(line, "subscribe_sync_status");
        status.owe(Ok(BridgeSyncStatusSnapshot {
            shown: BridgeSyncShown {
                status: BridgeSyncStatusWord::NotSynced,
                status_key: BridgeSyncStatusWord::NotSynced.key().into(),
                short_status_key: BridgeSyncStatusWord::NotSynced.short_key().into(),
                tone: BridgeSyncTone::Neutral,
                cause: None,
                fix: None,
                last_synced: None,
            },
            setup_running: false,
            has_cloud_home: false,
            undone_setup: None,
        }));
        let indicator = PullQueue::new(line, "subscribe_sync_indicator");
        indicator.owe(Ok(BridgeSyncIndicator { moving: false, held: false, failure: None }));
        let syncing = PullQueue::new(line, "subscribe_syncing");
        syncing.owe(Ok(BridgeSyncing { syncing: false }));
        let uploading = PullQueue::new(line, "subscribe_uploading_line");
        uploading.owe(Ok(None));
        let pinning = PullQueue::new(line, "subscribe_pinning_line");
        pinning.owe(Ok(None));
        let moving = PullQueue::new(line, "subscribe_moving_to_this_device_line");
        moving.owe(Ok(None));
        let bars = FakeStream::new(line, "feed_activity_bars");
        Self { status, indicator, syncing, uploading, pinning, moving, bars }
    }

    pub fn subscriptions(&self) -> SyncSubscriptions<FakeStream<BridgeFastValueChange>> {
        SyncSubscriptions {
            status: PulledValues::map(self.status.clone(), std::convert::identity),
            indicator: PulledValues::map(self.indicator.clone(), std::convert::identity),
            syncing: PulledValues::map(self.syncing.clone(), std::convert::identity),
            uploading: PulledValues::map(self.uploading.clone(), std::convert::identity),
            pinning: PulledValues::map(self.pinning.clone(), std::convert::identity),
            moving: PulledValues::map(self.moving.clone(), std::convert::identity),
            bars: self.bars.clone(),
        }
    }
}
