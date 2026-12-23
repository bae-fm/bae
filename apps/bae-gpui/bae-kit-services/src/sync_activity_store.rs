use std::{collections::BTreeMap, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeActivityLine, BridgeDownloadQueueActivity, BridgeError, BridgeFastValueChange,
    BridgeSyncIndicator, BridgeUploadQueueActivity, BugReporter,
};
use bae_gpui_bae_kit_store::{FastStream, LatestFeed, LatestSource, LatestStream, ValueFollowing};
use gpui::{App, AppContext, Entity};

use crate::playback_store::write;

/// The reads that can fail, each until it is read again. `Bars` is the stream of the transfer
/// lines' bars, which is read again when a line's bar arrives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SyncActivityRead {
    Indicator,
    Syncing,
    Uploads,
    Pins,
    MovingToThisDevice,
    Bars,
}

type Failures = Entity<BTreeMap<SyncActivityRead, BridgeError>>;

/// What sync is doing on this device, as core reports it: the title bar's button and the panel it
/// opens read it here. Each read has its own live query in core and its own value here: the
/// indicator, whether a pass moves, and each transfer line.
#[derive(Clone)]
pub struct SyncActivityStore {
    indicator: Entity<Option<BridgeSyncIndicator>>,
    syncing: Entity<bool>,
    uploads: Entity<Option<BridgeUploadQueueActivity>>,
    pins: Entity<Option<BridgeDownloadQueueActivity>>,
    moving_to_this_device: Entity<Option<BridgeDownloadQueueActivity>>,
    bars: LatestStream<f64>,
    failures: Failures,
    /// Follow each line's bar, to hear that the bars were read again.
    _bar_arrivals: Rc<[ValueFollowing<f64>; 3]>,
}

impl SyncActivityStore {
    pub fn new(cx: &mut App) -> Self {
        let bars = LatestStream::default();
        let failures: Failures = cx.new(|_| BTreeMap::new());
        let lines = [
            BridgeActivityLine::Uploads,
            BridgeActivityLine::Pins,
            BridgeActivityLine::MovingToThisDevice,
        ];
        let bar_arrivals = lines.map(|line| {
            let failures = failures.clone();
            let (_, following) = bars.source(bar_key(line)).follow(move |value, cx| {
                if value.is_some() {
                    succeed(&failures, SyncActivityRead::Bars, cx);
                }
            });
            following
        });
        Self {
            indicator: cx.new(|_| None),
            syncing: cx.new(|_| false),
            uploads: cx.new(|_| None),
            pins: cx.new(|_| None),
            moving_to_this_device: cx.new(|_| None),
            bars,
            failures,
            _bar_arrivals: Rc::new(bar_arrivals),
        }
    }

    /// What the indicator shows: sync's failure, whether it spins and whether it shows the pause
    /// symbol.
    pub fn indicator(&self) -> &Entity<Option<BridgeSyncIndicator>> {
        &self.indicator
    }

    /// Whether coven's sync state is syncing: the panel's Syncing changes line shows while it is.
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

    /// Why a read couldn't be read, until it is read again.
    pub fn error<'a>(&self, cx: &'a App) -> Option<&'a BridgeError> {
        self.failures.read(cx).values().next()
    }

    /// The share of a transfer line's batch bytes done, which the stream hands the view that draws
    /// its bar.
    pub fn bar(&self, line: BridgeActivityLine) -> LatestSource<f64> {
        self.bars.source(bar_key(line))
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

    pub fn fail(&self, error: BridgeError, read: SyncActivityRead, cx: &mut App) {
        record(&self.failures, error, read, cx);
    }

    /// Fill the transfer lines' bars, showing a failed read as the panel's failure to read sync's
    /// state. `log` hears each failed read.
    pub fn feed_bars(
        &self,
        source: Arc<impl FastStream<Change = BridgeFastValueChange>>,
        reporter: Arc<dyn BugReporter>,
        log: impl Fn(&BridgeError) + 'static,
        cx: &App,
    ) -> LatestFeed<f64> {
        let failures = self.failures.clone();
        self.bars.feed_bars(
            source,
            reporter,
            move |error, cx| {
                log(&error);
                record(&failures, error, SyncActivityRead::Bars, cx);
            },
            cx,
        )
    }
}

/// Core keys each line's bar by the line's number as decimal text.
fn bar_key(line: BridgeActivityLine) -> String {
    (line as u8).to_string()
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
