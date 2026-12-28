use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    AppHandle, BridgeDownloadQueueActivity, BridgeError, BridgeFastValueChange,
    BridgeMetadataActivity, BridgeSyncIndicator, BridgeSyncStatusSnapshot, BridgeSyncing,
    BridgeUploadQueueActivity, FastValueStream,
};
use bae_gpui_bae_kit_store::{
    pulled, FastStream, PulledValues, ScreenSubscription, SubscriptionEnd, UnansweredCount,
};
use gpui::{App, Context};

use crate::{
    common_subscriptions::{read, CancelError, ReadError},
    SyncActivityRead, SyncActivityStore, SyncStatusStore,
};

/// The sync reads and the transfer lines' bars that the open library's handle gives.
pub struct SyncSources<F: FastStream<Change = BridgeFastValueChange>> {
    pub status: Arc<PulledValues<BridgeSyncStatusSnapshot>>,
    pub indicator: Arc<PulledValues<BridgeSyncIndicator>>,
    pub syncing: Arc<PulledValues<BridgeSyncing>>,
    pub uploading: Arc<PulledValues<Option<BridgeUploadQueueActivity>>>,
    pub pinning: Arc<PulledValues<Option<BridgeDownloadQueueActivity>>>,
    pub moving: Arc<PulledValues<Option<BridgeDownloadQueueActivity>>>,
    pub metadata: Arc<PulledValues<Option<BridgeMetadataActivity>>>,
    pub bars: Arc<F>,
}

impl SyncSources<FastValueStream> {
    pub(crate) fn live(handle: &AppHandle) -> Self {
        let sync = handle.sync();
        Self {
            status: pulled!(sync.subscribe_sync_status()),
            indicator: pulled!(sync.subscribe_sync_indicator()),
            syncing: pulled!(sync.subscribe_syncing()),
            uploading: pulled!(sync.subscribe_uploading_line()),
            pinning: pulled!(sync.subscribe_pinning_line()),
            moving: pulled!(sync.subscribe_moving_to_this_device_line()),
            metadata: pulled!(sync.subscribe_downloading_metadata_line()),
            bars: handle.feed_activity_bars(),
        }
    }
}

/// The reads of what sync is doing and what it waits on, for the status line and the Activity
/// panel, each a live read of its own.
pub(crate) struct SyncSubscriptions([ScreenSubscription; 7]);

impl SyncSubscriptions {
    /// Start each read of `sources`, whose bars the caller feeds. A failed read goes to its store,
    /// and `log` hears it and each failed cancellation.
    pub(crate) fn start<F: FastStream<Change = BridgeFastValueChange>, T: 'static>(
        sources: SyncSources<F>,
        status: SyncStatusStore,
        activity: SyncActivityStore,
        unanswered: &UnansweredCount,
        log: Rc<CancelError>,
        cx: &Context<T>,
    ) -> Self {
        let heard = log.clone();
        let failed: Rc<ReadError> = Rc::new(move |operation, error, _| heard(operation, error));
        let failures = (failed, log);
        let status = follow(
            sources.status,
            "Read sync status",
            &status,
            |store, status, cx| store.apply(status, cx),
            |store, error, cx| store.fail(error, cx),
            unanswered,
            &failures,
            cx,
        );
        let indicator = follow(
            sources.indicator,
            "Read the sync indicator",
            &activity,
            |store, indicator, cx| store.apply_indicator(indicator, cx),
            |store, error, cx| store.fail(error, SyncActivityRead::Indicator, cx),
            unanswered,
            &failures,
            cx,
        );
        let syncing = follow(
            sources.syncing,
            "Read whether changes are syncing",
            &activity,
            |store, value: BridgeSyncing, cx| store.apply_syncing(value.syncing, cx),
            |store, error, cx| store.fail(error, SyncActivityRead::Syncing, cx),
            unanswered,
            &failures,
            cx,
        );
        let uploading = follow(
            sources.uploading,
            "Read the Uploading line",
            &activity,
            |store, uploads, cx| store.apply_uploads(uploads, cx),
            |store, error, cx| store.fail(error, SyncActivityRead::Uploads, cx),
            unanswered,
            &failures,
            cx,
        );
        let pinning = follow(
            sources.pinning,
            "Read the Pinning line",
            &activity,
            |store, pins, cx| store.apply_pins(pins, cx),
            |store, error, cx| store.fail(error, SyncActivityRead::Pins, cx),
            unanswered,
            &failures,
            cx,
        );
        let moving = follow(
            sources.moving,
            "Read the Moving to this device line",
            &activity,
            |store, moving, cx| store.apply_moving_to_this_device(moving, cx),
            |store, error, cx| store.fail(error, SyncActivityRead::MovingToThisDevice, cx),
            unanswered,
            &failures,
            cx,
        );
        let metadata = follow(
            sources.metadata,
            "Read the Downloading metadata line",
            &activity,
            |store, metadata, cx| store.apply_metadata(metadata, cx),
            |store, error, cx| store.fail(error, SyncActivityRead::Metadata, cx),
            unanswered,
            &failures,
            cx,
        );
        Self([status, indicator, syncing, uploading, pinning, moving, metadata])
    }

    pub(crate) fn stop(&mut self) -> [SubscriptionEnd; 7] {
        self.0.each_mut().map(ScreenSubscription::stop)
    }
}

/// One read of a sync value, which goes to `store`.
fn follow<S: Clone + 'static, V: PartialEq + 'static, T: 'static>(
    source: Arc<PulledValues<V>>,
    operation: &'static str,
    store: &S,
    apply: fn(&S, V, &mut App),
    fail: fn(&S, BridgeError, &mut App),
    unanswered: &UnansweredCount,
    failures: &(Rc<ReadError>, Rc<CancelError>),
    cx: &Context<T>,
) -> ScreenSubscription {
    let store = store.clone();
    read(source, unanswered, operation, failures, cx, move |_, answer, cx| match answer {
        Ok(value) => apply(&store, value, cx),
        Err(error) => fail(&store, error, cx),
    })
}
