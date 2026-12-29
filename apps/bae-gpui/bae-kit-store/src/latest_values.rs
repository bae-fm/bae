use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    fmt::Debug,
    future::Future,
    rc::{Rc, Weak},
    sync::Arc,
};

use bae_gpui_bae_kit::{
    bridge_words::BridgeErrorDetails,
    diagnostics::{AppBug, BugReports},
    BeforeResetDeletionChange, BeforeResetDeletionStream, BridgeActivityBar, BridgeActivityLine,
    BridgeBootstrapStep, BridgeClosingProgress, BridgeDownloadTransferProgress, BridgeError,
    BridgeErrorCategory, BridgeFastValue, BridgeFastValueChange, BridgeFolderScanCount,
    BridgeImportFastValue, BridgeImportFastValueChange, BridgeMoveToThisDeviceProgress,
    BridgeOpenProgress, BridgeReleaseUploadTransfer, BridgeSelectionActionProgress,
    BridgeStorageSetupChange, BridgeStorageSetupProgress, BridgeStorageSetupStream,
    BridgeTrackBuffered, BridgeTrackBufferedChange, BridgeTransfersFastValue,
    BridgeTransfersFastValueChange, BridgeUploadTransfer, FastValueStream, ImportFastValueStream,
    SetupLine, ShareChange, ShareStream, TrackBufferedStream, TransfersFastValueStream,
};
use gpui::{App, AsyncApp, Task};

/// A component's fast stream returns batches of its own typed changes.
pub trait FastStream: Send + Sync + 'static {
    type Change: 'static;

    fn next(self: Arc<Self>)
        -> impl Future<Output = Result<Vec<Self::Change>, BridgeError>> + Send;
    fn cancel(&self);
}

impl FastStream for FastValueStream {
    type Change = BridgeFastValueChange;

    fn next(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<Vec<Self::Change>, BridgeError>> + Send {
        FastValueStream::next(self)
    }

    fn cancel(&self) {
        FastValueStream::cancel(self);
    }
}

impl FastStream for BridgeStorageSetupStream {
    type Change = BridgeStorageSetupChange;

    async fn next(self: Arc<Self>) -> Result<Vec<Self::Change>, BridgeError> {
        BridgeStorageSetupStream::next(self).await
    }

    fn cancel(&self) {
        BridgeStorageSetupStream::cancel(self);
    }
}

impl FastStream for ShareStream {
    type Change = ShareChange;

    async fn next(self: Arc<Self>) -> Result<Vec<Self::Change>, BridgeError> {
        ShareStream::next(self).await
    }

    fn cancel(&self) {
        ShareStream::cancel(self);
    }
}

impl FastStream for BeforeResetDeletionStream {
    type Change = BeforeResetDeletionChange;

    async fn next(self: Arc<Self>) -> Result<Vec<Self::Change>, BridgeError> {
        BeforeResetDeletionStream::next(self).await
    }

    fn cancel(&self) {
        BeforeResetDeletionStream::cancel(self);
    }
}

impl FastStream for TrackBufferedStream {
    type Change = BridgeTrackBufferedChange;

    fn next(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<Vec<Self::Change>, BridgeError>> + Send {
        TrackBufferedStream::next(self)
    }

    fn cancel(&self) {
        TrackBufferedStream::cancel(self);
    }
}

impl FastStream for TransfersFastValueStream {
    type Change = BridgeTransfersFastValueChange;

    async fn next(self: Arc<Self>) -> Result<Vec<Self::Change>, BridgeError> {
        TransfersFastValueStream::next(self).await
    }

    fn cancel(&self) {
        TransfersFastValueStream::cancel(self);
    }
}

impl FastStream for ImportFastValueStream {
    type Change = BridgeImportFastValueChange;

    async fn next(self: Arc<Self>) -> Result<Vec<Self::Change>, BridgeError> {
        ImportFastValueStream::next(self).await
    }

    fn cancel(&self) {
        ImportFastValueStream::cancel(self);
    }
}

/// How a value of a fast stream reached the view that draws it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FastValueArrival {
    /// What the key held when the view started to follow it, or a fixed value: the view shows it
    /// at once.
    Current,
    /// A new value the stream pushed: a bar or ring glides to it over the time until the next one
    /// is due.
    Pushed,
}

type Listener<V> = dyn Fn(Option<&V>, &mut App);

struct Key<V> {
    value: Option<V>,
    listeners: Vec<Weak<Listener<V>>>,
}

type Keys<V> = Rc<RefCell<HashMap<Vec<u8>, Key<V>>>>;

/// The latest value of each key, published directly to the leaves following it.
pub struct LatestStream<V>(Keys<V>);

impl<V> Clone for LatestStream<V> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

/// A stream that holds nothing until a feed fills it.
impl<V> Default for LatestStream<V> {
    fn default() -> Self {
        Self(Rc::default())
    }
}

impl<V: Clone + PartialEq + 'static> LatestStream<V> {
    /// Whether `other` is this stream, as each clone of it is.
    pub fn is(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    /// One key of the stream, for the view that draws it.
    pub fn source(&self, key: impl Into<Vec<u8>>) -> LatestSource<V> {
        LatestSource { stream: self.clone(), key: key.into() }
    }

    /// The value of a stream that holds one, under the empty key.
    pub fn only(&self) -> LatestSource<V> {
        self.source(Vec::new())
    }

    /// Open a feed whose typed changes the caller divides into byte keys and values.
    pub fn feed<S: FastStream>(
        source: Arc<S>,
        split: impl Fn(S::Change) -> (Vec<u8>, Option<V>) + 'static,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Self, LatestFeed<V>) {
        let split = move |change| {
            let (key, value) = split(change);
            (key, Ok(value))
        };
        Self::open(source, split, on_error, cx)
    }

    /// Open a feed as `feed` does, where `split` can also answer a change with an error: its key
    /// then holds nothing, and `on_error` hears the error.
    fn open<S: FastStream>(
        source: Arc<S>,
        split: impl Fn(S::Change) -> (Vec<u8>, Result<Option<V>, BridgeError>) + 'static,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Self, LatestFeed<V>) {
        let stream = Self::default();
        let feed = stream.fill(source, move |change, _| split(change), on_error, cx);
        (stream, feed)
    }

    /// Fill this stream from `source`, as `open` does.
    fn fill<S: FastStream>(
        &self,
        source: Arc<S>,
        split: impl Fn(S::Change, &mut App) -> (Vec<u8>, Result<Option<V>, BridgeError>) + 'static,
        mut on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> LatestFeed<V> {
        let read = self.clone();
        let pull = source.clone();
        let cancel = Rc::new(Cancel(Cell::new(Some(Box::new(move || source.cancel())))));
        let on_end = cancel.clone();
        let task = cx.spawn(async move |app| {
            loop {
                match pull.clone().next().await {
                    Ok(changes) => app.update(|cx| {
                        for change in changes {
                            if on_end.is_cancelled() {
                                break;
                            }
                            let (key, value) = split(change, cx);
                            match value {
                                Ok(value) => read.take(key, value, cx),
                                Err(error) => {
                                    read.take(key, None, cx);
                                    on_error(error, cx);
                                }
                            }
                        }
                    }),
                    Err(error) if error.is_silent() => break,
                    Err(error) => app.update(|cx| on_error(error, cx)),
                }
                if on_end.is_cancelled() {
                    break;
                }
            }
            on_end.run();
            app.update(|cx| deliver(read.clear(), None, cx));
        });
        LatestFeed { stream: self.clone(), cancel, app: cx.to_async(), task: Some(task) }
    }

    /// Fill a stream from changes whose values come in several kinds. `split` divides a change
    /// into its key and value, and `read` takes what the key holds out of a value of this
    /// stream's kind, or gives the value back. A value of another kind is a bug in the bridge:
    /// its key holds nothing, the first such value goes to `reporter`, and `other_kind` answers
    /// what that internal error is to the feed.
    fn fill_kind<S: FastStream, K: Debug + 'static>(
        &self,
        source: Arc<S>,
        split: impl Fn(S::Change) -> (Vec<u8>, Option<K>) + 'static,
        read: impl Fn(K, &mut App) -> Result<Option<V>, K> + 'static,
        name: &'static str,
        reporter: BugReports,
        other_kind: fn(BridgeError) -> Result<Option<V>, BridgeError>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> LatestFeed<V> {
        let reported = Cell::new(false);
        let split = move |change, cx: &mut App| {
            let (key, value) = split(change);
            let value = match value.map(|value| read(value, cx)).transpose() {
                Ok(value) => Ok(value.flatten()),
                Err(other) if !reported.replace(true) => {
                    let bug = AppBug::with_local_detail(
                        "A feed delivered a value of another kind",
                        format!("the {name} feed delivered {other:?}"),
                    );
                    let error = BridgeError::diagnostic(BridgeErrorCategory::Internal, &bug);
                    reporter.report("Read a fast value", bug);
                    other_kind(error)
                }
                Err(_) => Ok(None),
            };
            (key, value)
        };
        self.fill(source, split, on_error, cx)
    }

    /// Open a stream and fill it as `fill_kind` does.
    fn feed_kind<S: FastStream, K: Debug + 'static>(
        source: Arc<S>,
        split: impl Fn(S::Change) -> (Vec<u8>, Option<K>) + 'static,
        read: fn(K) -> Result<V, K>,
        name: &'static str,
        reporter: BugReports,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Self, LatestFeed<V>) {
        let stream = Self::default();
        let read = move |value, _: &mut App| read(value).map(Some);
        let feed = stream.fill_kind(source, split, read, name, reporter, Err, on_error, cx);
        (stream, feed)
    }

    /// Fill this stream as `fill_kind` does, from a feed that answers no pull with a failure: a
    /// pulled failure of it is the bridge's bug, which goes to `reporter` as a failure of
    /// `action`. A value of another kind, once reported, is no failed read.
    fn fill_kind_without_failed_pulls<S: FastStream, K: Debug + 'static>(
        &self,
        source: Arc<S>,
        split: impl Fn(S::Change) -> (Vec<u8>, Option<K>) + 'static,
        read: impl Fn(K, &mut App) -> Result<Option<V>, K> + 'static,
        name: &'static str,
        action: &'static str,
        reporter: BugReports,
        cx: &App,
    ) -> LatestFeed<V> {
        let pulled = reporter.clone();
        self.fill_kind(
            source,
            split,
            read,
            name,
            reporter,
            // The reporter has heard of the value, and no read failed.
            |_| Ok(None),
            move |error, _| {
                pulled.report(action, AppBug::of_error("The feed answered an error", &error));
            },
            cx,
        )
    }

    /// Fill a stream of one kind of transfer value.
    fn fill_transfers(
        &self,
        source: Arc<impl FastStream<Change = BridgeTransfersFastValueChange>>,
        read: fn(BridgeTransfersFastValue) -> Result<V, BridgeTransfersFastValue>,
        name: &'static str,
        reporter: BugReports,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> LatestFeed<V> {
        let split = |change: BridgeTransfersFastValueChange| (change.key, change.value);
        let read = move |value, _: &mut App| read(value).map(Some);
        self.fill_kind(source, split, read, name, reporter, Err, on_error, cx)
    }

    fn take(&self, key: Vec<u8>, value: Option<V>, cx: &mut App) {
        let listeners = {
            let mut keys = self.0.borrow_mut();
            let entry = keys
                .entry(key.clone())
                .or_insert_with(|| Key { value: None, listeners: Vec::new() });
            if entry.value == value {
                remove_unheld(&mut keys, &key);
                return;
            }
            entry.value = value.clone();
            let listeners = entry.listeners.clone();
            remove_unheld(&mut keys, &key);
            listeners
        };
        deliver(listeners, value.as_ref(), cx);
    }

    fn clear(&self) -> Vec<Weak<Listener<V>>> {
        let mut keys = self.0.borrow_mut();
        let listeners = keys
            .values_mut()
            .filter_map(|entry| entry.value.take().map(|_| entry.listeners.clone()))
            .flatten()
            .collect();
        keys.retain(|_, entry| !entry.listeners.is_empty());
        listeners
    }
}

impl LatestStream<BridgeReleaseUploadTransfer> {
    /// Fill with each release's upload transfer, by release id.
    pub fn fed(
        &self,
        source: Arc<impl FastStream<Change = BridgeTransfersFastValueChange>>,
        reporter: BugReports,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> LatestFeed<BridgeReleaseUploadTransfer> {
        self.fill_transfers(
            source,
            |value| match value {
                BridgeTransfersFastValue::ReleaseUpload { transfer } => Ok(transfer),
                other => Err(other),
            },
            "release upload",
            reporter,
            on_error,
            cx,
        )
    }
}

impl LatestStream<BridgeUploadTransfer> {
    /// Fill with the files being sent together, while any is.
    pub fn fed(
        &self,
        source: Arc<impl FastStream<Change = BridgeTransfersFastValueChange>>,
        reporter: BugReports,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> LatestFeed<BridgeUploadTransfer> {
        self.fill_transfers(
            source,
            |value| match value {
                BridgeTransfersFastValue::UploadTotal { transfer } => Ok(transfer),
                other => Err(other),
            },
            "upload total",
            reporter,
            on_error,
            cx,
        )
    }
}

impl LatestStream<f64> {
    /// Fill with the shares `source` tells, each under its key, as for a stream of one value,
    /// whose key is empty.
    pub fn fed_shares<S: FastStream<Change = ShareChange>>(
        &self,
        source: Arc<S>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> LatestFeed<f64> {
        self.fill(source, |change, _| (change.key, Ok(change.value)), on_error, cx)
    }

    /// Fill with the share of each file in flight its object has moved, by file id.
    pub fn fed(
        &self,
        source: Arc<impl FastStream<Change = BridgeTransfersFastValueChange>>,
        reporter: BugReports,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> LatestFeed<f64> {
        self.fill_transfers(
            source,
            |value| match value {
                BridgeTransfersFastValue::FileShare { fraction } => Ok(fraction),
                other => Err(other),
            },
            "file share",
            reporter,
            on_error,
            cx,
        )
    }

    /// Fill with the share of its listed folders each folder scan has read, by watched folder
    /// path, and under the empty key over all of them.
    pub fn fed_folder_scans(
        &self,
        source: Arc<impl FastStream<Change = BridgeImportFastValueChange>>,
        reporter: BugReports,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> LatestFeed<f64> {
        self.fill_kind(
            source,
            |change| (change.key, change.value),
            |value, _| match value {
                BridgeImportFastValue::FolderScanCount { count } => Ok(Some(count.share)),
                other => Err(other),
            },
            "folder scan share",
            reporter,
            Err,
            on_error,
            cx,
        )
    }

    /// Fill with the share of each Activity line's work done. `on_line` hears, for each changed
    /// line, why its latest read failed, or nothing when it read; a line whose read failed, or
    /// that has nothing counted, holds no share. A pulled failure of the stream is the bridge's
    /// bug, which goes to `reporter`.
    pub fn feed_bars(
        &self,
        source: Arc<impl FastStream<Change = BridgeFastValueChange>>,
        reporter: BugReports,
        on_line: impl Fn(BridgeActivityLine, Option<BridgeError>, &mut App) + 'static,
        cx: &App,
    ) -> LatestFeed<f64> {
        self.fill_kind_without_failed_pulls(
            source,
            |change: BridgeFastValueChange| {
                let key = change.key.clone();
                (change.key, change.value.map(|value| (key, value)))
            },
            move |(key, value), cx| {
                let lines = [
                    BridgeActivityLine::Uploads,
                    BridgeActivityLine::Pins,
                    BridgeActivityLine::MovingToThisDevice,
                    BridgeActivityLine::SyncingChanges,
                ];
                let Some(line) = lines.into_iter().find(|line| line.stream_key() == key) else {
                    return Err((key, value));
                };
                match value {
                    BridgeFastValue::ActivityBar { bar: BridgeActivityBar::Share { fraction } } => {
                        on_line(line, None, cx);
                        Ok(Some(fraction))
                    }
                    BridgeFastValue::ActivityBar { bar: BridgeActivityBar::Uncounted } => {
                        on_line(line, None, cx);
                        Ok(None)
                    }
                    BridgeFastValue::ActivityBar { bar: BridgeActivityBar::Failed { error } } => {
                        on_line(line, Some(error), cx);
                        Ok(None)
                    }
                    other => Err((key, other)),
                }
            },
            "Activity bar",
            "Read the Activity lines' bars",
            reporter,
            cx,
        )
    }

    /// One line's bar of a stream that `feed_bars` fills.
    pub fn bar(&self, line: BridgeActivityLine) -> LatestSource<f64> {
        self.source(line.stream_key())
    }
}

impl LatestStream<BridgeDownloadTransferProgress> {
    /// Fill with each downloading release's bytes and rate, by release id. The feed has no
    /// failed reads, so a pulled failure of it is the bridge's bug, which goes to `reporter`.
    pub fn fed(
        &self,
        source: Arc<impl FastStream<Change = BridgeTransfersFastValueChange>>,
        reporter: BugReports,
        cx: &App,
    ) -> LatestFeed<BridgeDownloadTransferProgress> {
        self.fill_kind_without_failed_pulls(
            source,
            |change: BridgeTransfersFastValueChange| (change.key, change.value),
            |value, _| match value {
                BridgeTransfersFastValue::Download { progress } => Ok(Some(progress)),
                other => Err(other),
            },
            "download",
            "Read download progress",
            reporter,
            cx,
        )
    }
}

impl LatestStream<BridgeMoveToThisDeviceProgress> {
    /// Fill with how far each release moving to this device has downloaded, by release id.
    pub fn fed(
        &self,
        source: Arc<impl FastStream<Change = BridgeTransfersFastValueChange>>,
        reporter: BugReports,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> LatestFeed<BridgeMoveToThisDeviceProgress> {
        self.fill_transfers(
            source,
            |value| match value {
                BridgeTransfersFastValue::MoveToThisDevice { progress } => Ok(progress),
                other => Err(other),
            },
            "move",
            reporter,
            on_error,
            cx,
        )
    }
}

impl LatestStream<u8> {
    /// Fill with each exporting release's percent, by release id.
    pub fn fed(
        &self,
        source: Arc<impl FastStream<Change = BridgeTransfersFastValueChange>>,
        reporter: BugReports,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> LatestFeed<u8> {
        self.fill_transfers(
            source,
            |value| match value {
                BridgeTransfersFastValue::ExportPercent { percent } => Ok(percent),
                other => Err(other),
            },
            "export percent",
            reporter,
            on_error,
            cx,
        )
    }
}

impl LatestStream<u32> {
    /// Fill with how far through its step each running import is, by candidate key.
    pub fn fed(
        &self,
        source: Arc<impl FastStream<Change = BridgeImportFastValueChange>>,
        reporter: BugReports,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> LatestFeed<u32> {
        self.fill_kind(
            source,
            |change| (change.key, change.value),
            |value, _| match value {
                BridgeImportFastValue::ImportPercent { percent } => Ok(Some(percent)),
                other => Err(other),
            },
            "import percent",
            reporter,
            Err,
            on_error,
            cx,
        )
    }
}

impl LatestStream<BridgeFolderScanCount> {
    /// Fill with how many of its listed folders each folder scan has read, by watched folder
    /// path, and under the empty key over all of them.
    pub fn fed(
        &self,
        source: Arc<impl FastStream<Change = BridgeImportFastValueChange>>,
        reporter: BugReports,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> LatestFeed<BridgeFolderScanCount> {
        self.fill_kind(
            source,
            |change| (change.key, change.value),
            |value, _| match value {
                BridgeImportFastValue::FolderScanCount { count } => Ok(Some(count)),
                other => Err(other),
            },
            "folder scan count",
            reporter,
            Err,
            on_error,
            cx,
        )
    }
}

impl LatestStream<BridgeSelectionActionProgress> {
    /// How far a bulk action over an import list's selection has got, while it runs.
    pub fn bulk_action_progress(
        source: Arc<impl FastStream<Change = BridgeImportFastValueChange>>,
        reporter: BugReports,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Self, LatestFeed<BridgeSelectionActionProgress>) {
        Self::feed_kind(
            source,
            |change| (change.key, change.value),
            |value| match value {
                BridgeImportFastValue::SelectionActionProgress { progress } => Ok(progress),
                other => Err(other),
            },
            "selection action",
            reporter,
            on_error,
            cx,
        )
    }
}

impl LatestStream<BridgeStorageSetupProgress> {
    /// How far a storage setup has come, while it runs a step.
    pub fn storage_setup_progress(
        source: Arc<impl FastStream<Change = BridgeStorageSetupChange>>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Self, LatestFeed<BridgeStorageSetupProgress>) {
        Self::feed(source, |change| (change.key, change.value), on_error, cx)
    }
}

impl LatestStream<BridgeTrackBuffered> {
    /// The parts of the playing track whose bytes this device holds, under its track id.
    pub fn track_buffered(
        source: Arc<impl FastStream<Change = BridgeTrackBufferedChange>>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Self, LatestFeed<BridgeTrackBuffered>) {
        Self::feed(source, |change| (change.key, change.value), on_error, cx)
    }
}

impl LatestStream<BridgeOpenProgress> {
    /// How far an open of a library has come, while it runs a step.
    pub fn open_progress(
        source: Arc<impl FastStream<Change = BridgeFastValueChange>>,
        reporter: BugReports,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Self, LatestFeed<BridgeOpenProgress>) {
        Self::feed_kind(
            source,
            |change| (change.key, change.value),
            |value| match value {
                BridgeFastValue::OpenProgress { progress } => Ok(progress),
                other => Err(other),
            },
            "open progress",
            reporter,
            on_error,
            cx,
        )
    }
}

impl LatestStream<BridgeClosingProgress> {
    /// The step a library's close or removal runs, while it runs one.
    pub fn closing_steps(
        source: Arc<impl FastStream<Change = BridgeFastValueChange>>,
        reporter: BugReports,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Self, LatestFeed<BridgeClosingProgress>) {
        Self::feed_kind(
            source,
            |change| (change.key, change.value),
            |value| match value {
                BridgeFastValue::ClosingStep { progress } => Ok(progress),
                other => Err(other),
            },
            "closing step",
            reporter,
            on_error,
            cx,
        )
    }
}

impl LatestStream<SetupLine> {
    /// The step a setup call runs, its own or one coven runs as the call sets storage up.
    pub fn setup_lines(
        source: Arc<impl FastStream<Change = BridgeFastValueChange>>,
        reporter: BugReports,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Self, LatestFeed<SetupLine>) {
        Self::feed_kind(
            source,
            |change| (change.key, change.value),
            |value| match value {
                BridgeFastValue::SetupProgress { progress } => Ok(SetupLine::Step(progress)),
                BridgeFastValue::StorageSetupProgress { progress } => {
                    Ok(SetupLine::Storage(progress))
                }
                other => Err(other),
            },
            "setup line",
            reporter,
            on_error,
            cx,
        )
    }
}

impl LatestStream<BridgeBootstrapStep> {
    /// The counted step a restore, join or reset runs, while it runs one.
    pub fn bootstrap_steps(
        source: Arc<impl FastStream<Change = BridgeFastValueChange>>,
        reporter: BugReports,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Self, LatestFeed<BridgeBootstrapStep>) {
        Self::feed_kind(
            source,
            |change| (change.key, change.value),
            |value| match value {
                BridgeFastValue::BootstrapStep { step } => Ok(step),
                other => Err(other),
            },
            "bootstrap step",
            reporter,
            on_error,
            cx,
        )
    }
}

/// One key of a fast stream, which a view takes to follow that value.
pub struct LatestSource<V> {
    stream: LatestStream<V>,
    key: Vec<u8>,
}

impl<V> Clone for LatestSource<V> {
    fn clone(&self) -> Self {
        Self { stream: self.stream.clone(), key: self.key.clone() }
    }
}

impl<V: Clone + PartialEq + 'static> LatestSource<V> {
    /// Whether `other` names the same key of the same stream.
    pub fn is_same(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.stream.0, &other.stream.0) && self.key == other.key
    }

    /// Whether the key holds a value now, never what: a view that words whether a leaf following
    /// the key shows one reads this as it draws.
    pub fn holds_value(&self) -> bool {
        self.stream.0.borrow().get(&self.key).is_some_and(|key| key.value.is_some())
    }

    /// Attach a leaf and return what the key holds so it can present it immediately. `receive`
    /// hears each value the stream pushes after that.
    pub fn follow(
        &self,
        receive: impl Fn(Option<&V>, &mut App) + 'static,
    ) -> (Option<V>, ValueFollowing<V>) {
        let listener: Rc<Listener<V>> = Rc::new(receive);
        let mut keys = self.stream.0.borrow_mut();
        let entry = keys
            .entry(self.key.clone())
            .or_insert_with(|| Key { value: None, listeners: Vec::new() });
        entry.listeners.push(Rc::downgrade(&listener));
        (
            entry.value.clone(),
            ValueFollowing { keys: Rc::downgrade(&self.stream.0), key: self.key.clone(), listener },
        )
    }
}

fn remove_unheld<V>(keys: &mut HashMap<Vec<u8>, Key<V>>, key: &[u8]) {
    if keys.get(key).is_some_and(|entry| entry.value.is_none() && entry.listeners.is_empty()) {
        keys.remove(key);
    }
}

fn deliver<V>(listeners: Vec<Weak<Listener<V>>>, value: Option<&V>, cx: &mut App) {
    for listener in listeners {
        if let Some(listener) = listener.upgrade() {
            listener(value, cx);
        }
    }
}

/// Releasing the follower detaches the leaf before it can use another key.
pub struct ValueFollowing<V> {
    keys: Weak<RefCell<HashMap<Vec<u8>, Key<V>>>>,
    key: Vec<u8>,
    listener: Rc<Listener<V>>,
}

impl<V> Drop for ValueFollowing<V> {
    fn drop(&mut self) {
        if let Some(keys) = self.keys.upgrade() {
            let mut keys = keys.borrow_mut();
            if let Some(entry) = keys.get_mut(&self.key) {
                let listener = Rc::downgrade(&self.listener);
                entry.listeners.retain(|candidate| !candidate.ptr_eq(&listener));
                remove_unheld(&mut keys, &self.key);
            }
        }
    }
}

struct Cancel(Cell<Option<Box<dyn FnOnce()>>>);

impl Cancel {
    fn run(&self) {
        if let Some(cancel) = self.0.take() {
            cancel();
        }
    }

    fn is_cancelled(&self) -> bool {
        let cancel = self.0.take();
        let cancelled = cancel.is_none();
        self.0.set(cancel);
        cancelled
    }
}

/// The active pull loop. Dropping it cancels the source synchronously.
pub struct LatestFeed<V: Clone + PartialEq + 'static> {
    stream: LatestStream<V>,
    cancel: Rc<Cancel>,
    app: AsyncApp,
    task: Option<Task<()>>,
}

impl<V: Clone + PartialEq + 'static> Drop for LatestFeed<V> {
    fn drop(&mut self) {
        self.cancel.run();
        drop(self.task.take());
        let listeners = self.stream.clear();
        if !listeners.is_empty() {
            let app = self.app.clone();
            self.app
                .foreground_executor()
                .spawn(async move {
                    app.update(|cx| deliver(listeners, None, cx));
                })
                .detach();
        }
    }
}
