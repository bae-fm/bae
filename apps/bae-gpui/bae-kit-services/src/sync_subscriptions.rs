use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    AppHandle, BridgeActivityLine, BridgeDownloadQueueActivity, BridgeError, BridgeFastValue,
    BridgeFastValueChange, BridgeSyncIndicator, BridgeSyncStatusSnapshot, BridgeSyncing,
    BridgeUploadQueueActivity, FastValueStream,
};
use bae_gpui_bae_kit_store::{
    FastStream, LatestFeed, LatestStream, PulledValues, SubscriptionEnd, UnansweredCount,
    ValueFollowing,
};
use gpui::{App, Entity};

use crate::{settings_read::FollowedSettings, SettingsRead};

pub struct SyncSubscriptions<F: FastStream<Change = BridgeFastValueChange>> {
    pub status: Arc<PulledValues<BridgeSyncStatusSnapshot>>,
    pub indicator: Arc<PulledValues<BridgeSyncIndicator>>,
    pub syncing: Arc<PulledValues<BridgeSyncing>>,
    pub uploading: Arc<PulledValues<Option<BridgeUploadQueueActivity>>>,
    pub pinning: Arc<PulledValues<Option<BridgeDownloadQueueActivity>>>,
    pub moving: Arc<PulledValues<Option<BridgeDownloadQueueActivity>>>,
    pub bars: Arc<F>,
}

impl SyncSubscriptions<FastValueStream> {
    pub(crate) fn bridge(handle: &AppHandle) -> Self {
        let sync = handle.sync();
        macro_rules! pull {
            ($subscribe:ident) => {{
                let read = sync.$subscribe();
                let cancel = read.clone();
                PulledValues::new(move || read.clone().next(), move || cancel.clone().cancel())
            }};
        }
        Self {
            status: pull!(subscribe_sync_status),
            indicator: pull!(subscribe_sync_indicator),
            syncing: pull!(subscribe_syncing),
            uploading: pull!(subscribe_uploading_line),
            pinning: pull!(subscribe_pinning_line),
            moving: pull!(subscribe_moving_to_this_device_line),
            bars: handle.feed_activity_bars(),
        }
    }
}

pub struct SyncStatusStore(FollowedSettings<BridgeSyncStatusSnapshot>);

impl SyncStatusStore {
    pub fn status(&self) -> &Entity<SettingsRead<BridgeSyncStatusSnapshot>> {
        self.0.value()
    }

    pub fn stop(&mut self) -> SubscriptionEnd {
        self.0.stop()
    }
}

pub struct SyncActivityStore {
    indicator: FollowedSettings<BridgeSyncIndicator>,
    syncing: FollowedSettings<BridgeSyncing>,
    uploading: FollowedSettings<Option<BridgeUploadQueueActivity>>,
    pinning: FollowedSettings<Option<BridgeDownloadQueueActivity>>,
    moving: FollowedSettings<Option<BridgeDownloadQueueActivity>>,
    bars: LatestStream<f64>,
    _feed: LatestFeed<f64>,
}

impl SyncActivityStore {
    pub fn indicator(&self) -> &Entity<SettingsRead<BridgeSyncIndicator>> {
        self.indicator.value()
    }

    pub fn syncing(&self) -> &Entity<SettingsRead<BridgeSyncing>> {
        self.syncing.value()
    }

    pub fn uploading(&self) -> &Entity<SettingsRead<Option<BridgeUploadQueueActivity>>> {
        self.uploading.value()
    }

    pub fn pinning(&self) -> &Entity<SettingsRead<Option<BridgeDownloadQueueActivity>>> {
        self.pinning.value()
    }

    pub fn moving(&self) -> &Entity<SettingsRead<Option<BridgeDownloadQueueActivity>>> {
        self.moving.value()
    }

    pub fn follow_bar(
        &self,
        line: BridgeActivityLine,
        receive: impl Fn(Option<&f64>, &mut App) + 'static,
    ) -> (Option<f64>, ValueFollowing<f64>) {
        self.bars.follow((line as u8).to_string().into_bytes(), receive)
    }

    pub fn stop(mut self) -> [SubscriptionEnd; 5] {
        [
            self.indicator.stop(),
            self.syncing.stop(),
            self.uploading.stop(),
            self.pinning.stop(),
            self.moving.stop(),
        ]
    }
}

impl<F: FastStream<Change = BridgeFastValueChange>> SyncSubscriptions<F> {
    pub fn start(
        self,
        unanswered: &UnansweredCount,
        on_error: impl Fn(BridgeError) + 'static,
        cx: &mut App,
    ) -> (SyncStatusStore, SyncActivityStore) {
        let on_error: Rc<dyn Fn(BridgeError)> = Rc::new(on_error);
        let status = SyncStatusStore(FollowedSettings::start(
            None,
            self.status,
            unanswered,
            on_error.clone(),
            cx,
        ));
        let (bars, feed) = LatestStream::feed(
            self.bars,
            |change| {
                (
                    change.key,
                    change.value.map(|value| match value {
                        BridgeFastValue::BatchShare { fraction } => fraction,
                        other => panic!("The Activity bar feed delivered {other:?}"),
                    }),
                )
            },
            {
                let on_error = on_error.clone();
                move |error, _| on_error(error)
            },
            cx,
        );
        let activity = SyncActivityStore {
            indicator: FollowedSettings::start(
                None,
                self.indicator,
                unanswered,
                on_error.clone(),
                cx,
            ),
            syncing: FollowedSettings::start(None, self.syncing, unanswered, on_error.clone(), cx),
            uploading: FollowedSettings::start(
                None,
                self.uploading,
                unanswered,
                on_error.clone(),
                cx,
            ),
            pinning: FollowedSettings::start(None, self.pinning, unanswered, on_error.clone(), cx),
            moving: FollowedSettings::start(None, self.moving, unanswered, on_error, cx),
            bars,
            _feed: feed,
        };
        (status, activity)
    }
}
