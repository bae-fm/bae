use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    fmt::Debug,
    future::Future,
    rc::{Rc, Weak},
    sync::Arc,
};

use bae_gpui_bae_kit::{
    diagnostics::report_bug, BridgeActivityBar, BridgeBootstrapStep, BridgeClosingProgress,
    BridgeDownloadTransferProgress, BridgeError, BridgeErrorCategory, BridgeFastValue,
    BridgeFastValueChange, BridgeImportFastValue, BridgeImportFastValueChange,
    BridgeMoveToThisDeviceProgress, BridgeOpenProgress, BridgeReleaseUploadTransfer,
    BridgeSelectionActionProgress, BridgeStorageSetupChange, BridgeStorageSetupProgress,
    BridgeStorageSetupStream, BridgeTrackBuffered, BridgeTrackBufferedChange,
    BridgeTransfersFastValue, BridgeTransfersFastValueChange, BridgeUploadTransfer, BugReporter,
    FastValueStream, ImportFastValueStream, SetupLine, TrackBufferedStream,
    TransfersFastValueStream,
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
        let feed = stream.fill(source, split, on_error, cx);
        (stream, feed)
    }

    /// Fill this stream from `source`, as `open` does.
    fn fill<S: FastStream>(
        &self,
        source: Arc<S>,
        split: impl Fn(S::Change) -> (Vec<u8>, Result<Option<V>, BridgeError>) + 'static,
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
                            let (key, value) = split(change);
                            match value {
                                Ok(value) => read.take(key, value, cx),
                                Err(error) => {
                                    read.take(key, None, cx);
                                    on_error(error, cx);
                                }
                            }
                        }
                    }),
                    Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => break,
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
    /// into its key and value, and `read` takes this stream's kind out of the value, or the
    /// failed read the value tells for its key, or gives the value back. A key whose value tells
    /// a failed read holds nothing, and `on_error` hears the error. A value of another kind is a
    /// bug in the bridge: its key holds nothing, the first such value goes to `reporter`, and
    /// `other_kind` answers what that internal error is to the feed.
    fn fill_kind<S: FastStream, K: Debug + 'static>(
        &self,
        source: Arc<S>,
        split: impl Fn(S::Change) -> (Vec<u8>, Option<K>) + 'static,
        read: impl Fn(K) -> Result<Result<V, BridgeError>, K> + 'static,
        name: &'static str,
        reporter: Arc<dyn BugReporter>,
        other_kind: fn(BridgeError) -> Result<Option<V>, BridgeError>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> LatestFeed<V> {
        let reported = Cell::new(false);
        let split = move |change| {
            let (key, value) = split(change);
            let value = match value.map(&read).transpose() {
                Ok(value) => value.transpose(),
                Err(other) if !reported.replace(true) => {
                    let detail = format!("The {name} feed delivered {other:?}");
                    report_bug(reporter.as_ref(), "Read a fast value", &detail, &detail);
                    other_kind(BridgeError::diagnostic(BridgeErrorCategory::Internal, detail))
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
        reporter: Arc<dyn BugReporter>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Self, LatestFeed<V>) {
        let stream = Self::default();
        let read = move |value| read(value).map(Ok);
        let feed = stream.fill_kind(source, split, read, name, reporter, Err, on_error, cx);
        (stream, feed)
    }

    /// Fill a stream of one kind of transfer value.
    fn fill_transfers(
        &self,
        source: Arc<impl FastStream<Change = BridgeTransfersFastValueChange>>,
        read: fn(BridgeTransfersFastValue) -> Result<V, BridgeTransfersFastValue>,
        name: &'static str,
        reporter: Arc<dyn BugReporter>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> LatestFeed<V> {
        let split = |change: BridgeTransfersFastValueChange| (change.key, change.value);
        let read = move |value| read(value).map(Ok);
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
        reporter: Arc<dyn BugReporter>,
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
        reporter: Arc<dyn BugReporter>,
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
    /// Fill with the share of each file in flight its object has moved, by file id.
    pub fn fed(
        &self,
        source: Arc<impl FastStream<Change = BridgeTransfersFastValueChange>>,
        reporter: Arc<dyn BugReporter>,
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

    /// Fill with the share of each Activity line's batch bytes done, by the line's number as
    /// decimal text (`BridgeActivityLine`). A line whose latest read failed has none, and
    /// `on_error` hears why.
    pub fn feed_bars(
        &self,
        source: Arc<impl FastStream<Change = BridgeFastValueChange>>,
        reporter: Arc<dyn BugReporter>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> LatestFeed<f64> {
        self.fill_kind(
            source,
            |change| (change.key, change.value),
            |value| match value {
                BridgeFastValue::ActivityBar { bar: BridgeActivityBar::Share { fraction } } => {
                    Ok(Ok(fraction))
                }
                BridgeFastValue::ActivityBar { bar: BridgeActivityBar::Failed { error } } => {
                    Ok(Err(error))
                }
                other => Err(other),
            },
            "Activity bar",
            reporter,
            Err,
            on_error,
            cx,
        )
    }
}

impl LatestStream<BridgeDownloadTransferProgress> {
    /// Fill with each downloading release's bytes and rate, by release id. The feed has no
    /// failed reads, so a pulled failure of it is the bridge's bug, which goes to `reporter`.
    pub fn fed(
        &self,
        source: Arc<impl FastStream<Change = BridgeTransfersFastValueChange>>,
        reporter: Arc<dyn BugReporter>,
        cx: &App,
    ) -> LatestFeed<BridgeDownloadTransferProgress> {
        let pulled = reporter.clone();
        self.fill_kind(
            source,
            |change: BridgeTransfersFastValueChange| (change.key, change.value),
            |value| match value {
                BridgeTransfersFastValue::Download { progress } => Ok(Ok(progress)),
                other => Err(other),
            },
            "download",
            reporter,
            // The reporter has heard of the value, and no read failed.
            |_| Ok(None),
            move |error, _| {
                let detail = format!("The download feed answered {error:?}");
                report_bug(pulled.as_ref(), "Read download progress", &detail, &detail);
            },
            cx,
        )
    }
}

impl LatestStream<BridgeMoveToThisDeviceProgress> {
    /// Fill with how far each release moving to this device has downloaded, by release id.
    pub fn fed(
        &self,
        source: Arc<impl FastStream<Change = BridgeTransfersFastValueChange>>,
        reporter: Arc<dyn BugReporter>,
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
    /// Each exporting release's percent, by release id.
    pub fn export_percents(
        source: Arc<impl FastStream<Change = BridgeTransfersFastValueChange>>,
        reporter: Arc<dyn BugReporter>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Self, LatestFeed<u8>) {
        let stream = Self::default();
        let feed = stream.fill_transfers(
            source,
            |value| match value {
                BridgeTransfersFastValue::ExportPercent { percent } => Ok(percent),
                other => Err(other),
            },
            "export percent",
            reporter,
            on_error,
            cx,
        );
        (stream, feed)
    }
}

impl LatestStream<u32> {
    /// How far through its step each running import is, by candidate key.
    pub fn import_percents(
        source: Arc<impl FastStream<Change = BridgeImportFastValueChange>>,
        reporter: Arc<dyn BugReporter>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Self, LatestFeed<u32>) {
        Self::feed_kind(
            source,
            |change| (change.key, change.value),
            |value| match value {
                BridgeImportFastValue::ImportPercent { percent } => Ok(percent),
                other => Err(other),
            },
            "import percent",
            reporter,
            on_error,
            cx,
        )
    }
}

impl LatestStream<BridgeSelectionActionProgress> {
    /// How far a bulk action over an import list's selection has got, while it runs.
    pub fn bulk_action_progress(
        source: Arc<impl FastStream<Change = BridgeImportFastValueChange>>,
        reporter: Arc<dyn BugReporter>,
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
        reporter: Arc<dyn BugReporter>,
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
        reporter: Arc<dyn BugReporter>,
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
        reporter: Arc<dyn BugReporter>,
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
        reporter: Arc<dyn BugReporter>,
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

impl<V: Clone + PartialEq + 'static> LatestSource<V> {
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
