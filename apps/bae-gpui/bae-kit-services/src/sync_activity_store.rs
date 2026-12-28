use std::{collections::BTreeMap, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeActivityLine, BridgeActivityRing, BridgeDownloadQueueActivity,
    BridgeError, BridgeFastValueChange, BridgeMetadataActivity, BridgeRingLine,
    BridgeSyncIndicator, BridgeUploadQueueActivity,
};
use bae_gpui_bae_kit_store::{FastStream, LatestFeed, LatestSource, LatestStream, RingShare};
use gpui::{App, AppContext, Entity};

use crate::playback_store::write;

/// The reads that have a live query each and can fail, each until it is read again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SyncActivityRead {
    Indicator,
    Syncing,
    Uploads,
    Pins,
    MovingToThisDevice,
    Metadata,
    UploadsBar,
    PinsBar,
    MovingToThisDeviceBar,
    SyncingBar,
}

type Failures = Entity<BTreeMap<SyncActivityRead, BridgeError>>;

/// What sync is doing on this device, as core reports it: the title bar's button and the panel it
/// opens read it here. Each read has its own live query in core and its own value here: the
/// indicator, whether a pass moves, each transfer line and the Downloading metadata line.
#[derive(Clone)]
pub struct SyncActivityStore {
    indicator: Entity<Option<BridgeSyncIndicator>>,
    syncing: Entity<bool>,
    uploads: Entity<Option<BridgeUploadQueueActivity>>,
    pins: Entity<Option<BridgeDownloadQueueActivity>>,
    moving_to_this_device: Entity<Option<BridgeDownloadQueueActivity>>,
    metadata: Entity<Option<BridgeMetadataActivity>>,
    bars: LatestStream<f64>,
    failures: Failures,
}

impl SyncActivityStore {
    pub fn new(cx: &mut App) -> Self {
        Self {
            indicator: cx.new(|_| None),
            syncing: cx.new(|_| false),
            uploads: cx.new(|_| None),
            pins: cx.new(|_| None),
            moving_to_this_device: cx.new(|_| None),
            metadata: cx.new(|_| None),
            bars: LatestStream::default(),
            failures: cx.new(|_| BTreeMap::new()),
        }
    }

    /// What the indicator shows: sync's failure, its ring, whether it shows the pause symbol and
    /// whether metadata only waits.
    pub fn indicator(&self) -> &Entity<Option<BridgeSyncIndicator>> {
        &self.indicator
    }

    /// Whether the panel's Syncing changes line shows: coven's sync state is syncing, or bae
    /// sends a picture.
    pub fn syncing(&self) -> &Entity<bool> {
        &self.syncing
    }

    /// The Uploading line, while its batch holds a release.
    pub fn uploads(&self) -> &Entity<Option<BridgeUploadQueueActivity>> {
        &self.uploads
    }

    /// The Pinning line, while its batch holds a release.
    pub fn pins(&self) -> &Entity<Option<BridgeDownloadQueueActivity>> {
        &self.pins
    }

    /// The Moving to this device line, while its batch holds a release.
    pub fn moving_to_this_device(&self) -> &Entity<Option<BridgeDownloadQueueActivity>> {
        &self.moving_to_this_device
    }

    /// The Downloading metadata line, while anyone is left to download.
    pub fn metadata(&self) -> &Entity<Option<BridgeMetadataActivity>> {
        &self.metadata
    }

    /// Why a read couldn't be read, until it is read again.
    pub fn error<'a>(&self, cx: &'a App) -> Option<&'a BridgeError> {
        self.failures.read(cx).values().next()
    }

    /// The reads that failed and have not been read again, for a view to observe.
    pub fn failures(&self) -> &Entity<BTreeMap<SyncActivityRead, BridgeError>> {
        &self.failures
    }

    /// The share of a line's work done, which the stream hands the view that draws its bar.
    pub fn bar(&self, line: BridgeActivityLine) -> LatestSource<f64> {
        self.bars.bar(line)
    }

    /// What the indicator's `ring` shows: the source of the bar of the line it fills by, the
    /// Downloading metadata line's share, or the turning arc while it has neither.
    pub fn share(&self, ring: BridgeActivityRing, cx: &App) -> RingShare {
        let line = match ring {
            BridgeActivityRing::Turns => return RingShare::Turning,
            BridgeActivityRing::Fills { line } => line,
        };
        let line = match line {
            BridgeRingLine::Uploading => BridgeActivityLine::Uploads,
            BridgeRingLine::Pinning => BridgeActivityLine::Pins,
            BridgeRingLine::MovingToThisDevice => BridgeActivityLine::MovingToThisDevice,
            BridgeRingLine::SyncingChanges => BridgeActivityLine::SyncingChanges,
            BridgeRingLine::DownloadingMetadata => {
                return self
                    .metadata
                    .read(cx)
                    .as_ref()
                    .map_or(RingShare::Turning, |metadata| RingShare::Fixed(metadata.share));
            }
        };
        RingShare::Followed { source: self.bar(line), turns_without_share: true }
    }

    /// Whether the Syncing changes line's bar failed to read, until it is read again.
    pub fn syncing_bar_failed(&self, cx: &App) -> bool {
        self.failures.read(cx).contains_key(&SyncActivityRead::SyncingBar)
    }

    pub fn apply_indicator(&self, indicator: BridgeSyncIndicator, cx: &mut App) {
        write(&self.indicator, Some(indicator), cx);
        succeed(&self.failures, SyncActivityRead::Indicator, cx);
    }

    pub fn apply_syncing(&self, syncing: bool, cx: &mut App) {
        write(&self.syncing, syncing, cx);
        succeed(&self.failures, SyncActivityRead::Syncing, cx);
    }

    pub fn apply_uploads(&self, uploads: Option<BridgeUploadQueueActivity>, cx: &mut App) {
        write(&self.uploads, uploads, cx);
        succeed(&self.failures, SyncActivityRead::Uploads, cx);
    }

    pub fn apply_pins(&self, pins: Option<BridgeDownloadQueueActivity>, cx: &mut App) {
        write(&self.pins, pins, cx);
        succeed(&self.failures, SyncActivityRead::Pins, cx);
    }

    pub fn apply_moving_to_this_device(
        &self,
        moving: Option<BridgeDownloadQueueActivity>,
        cx: &mut App,
    ) {
        write(&self.moving_to_this_device, moving, cx);
        succeed(&self.failures, SyncActivityRead::MovingToThisDevice, cx);
    }

    pub fn apply_metadata(&self, metadata: Option<BridgeMetadataActivity>, cx: &mut App) {
        write(&self.metadata, metadata, cx);
        succeed(&self.failures, SyncActivityRead::Metadata, cx);
    }

    pub fn fail(&self, error: BridgeError, read: SyncActivityRead, cx: &mut App) {
        record(&self.failures, error, read, cx);
    }

    /// Fill the lines' bars, keeping each line's failed read until that line is read
    /// again. `log` hears each failed read.
    pub fn feed_bars(
        &self,
        source: Arc<impl FastStream<Change = BridgeFastValueChange>>,
        reporter: BugReports,
        log: impl Fn(&BridgeError) + 'static,
        cx: &App,
    ) -> LatestFeed<f64> {
        let failures = self.failures.clone();
        self.bars.feed_bars(
            source,
            reporter,
            move |line, failure, cx| {
                let read = match line {
                    BridgeActivityLine::Uploads => SyncActivityRead::UploadsBar,
                    BridgeActivityLine::Pins => SyncActivityRead::PinsBar,
                    BridgeActivityLine::MovingToThisDevice => {
                        SyncActivityRead::MovingToThisDeviceBar
                    }
                    BridgeActivityLine::SyncingChanges => SyncActivityRead::SyncingBar,
                };
                match failure {
                    Some(error) => {
                        log(&error);
                        record(&failures, error, read, cx);
                    }
                    None => succeed(&failures, read, cx),
                }
            },
            cx,
        )
    }
}

fn succeed(failures: &Failures, read: SyncActivityRead, cx: &mut App) {
    failures.update(cx, |failures, cx| {
        if failures.remove(&read).is_some() {
            cx.notify();
        }
    });
}

fn record(failures: &Failures, error: BridgeError, read: SyncActivityRead, cx: &mut App) {
    failures.update(cx, |failures, cx| {
        if failures.get(&read) != Some(&error) {
            failures.insert(read, error);
            cx.notify();
        }
    });
}
