use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    future::Future,
    rc::{Rc, Weak},
    sync::Arc,
};

use bae_gpui_bae_kit::{
    BridgeDownloadTransferProgress, BridgeError, BridgeFastValue, BridgeFastValueChange,
    BridgeImportFastValue, BridgeImportFastValueChange, BridgeMoveToThisDeviceProgress,
    BridgeReleaseUploadTransfer, BridgeSelectionActionProgress, BridgeStorageSetupChange,
    BridgeStorageSetupProgress, BridgeStorageSetupStream, BridgeTrackBuffered,
    BridgeTrackBufferedChange, BridgeTransfersFastValue, BridgeTransfersFastValueChange,
    BridgeUploadTransfer, FastValueStream, ImportFastValueStream, TrackBufferedStream,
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
        mut on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Self, LatestFeed<V>) {
        let stream = Self(Rc::default());
        let read = stream.clone();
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
                            read.take(key, value, cx);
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
        let feed =
            LatestFeed { stream: stream.clone(), cancel, app: cx.to_async(), task: Some(task) };
        (stream, feed)
    }

    /// Feed a stream of one kind of transfer value, which `read` takes out of each change.
    fn feed_transfers(
        source: Arc<impl FastStream<Change = BridgeTransfersFastValueChange>>,
        read: fn(BridgeTransfersFastValue) -> V,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Self, LatestFeed<V>) {
        Self::feed(source, move |change| (change.key, change.value.map(read)), on_error, cx)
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
    /// Each release's upload transfer, by release id.
    pub fn release_uploads(
        source: Arc<impl FastStream<Change = BridgeTransfersFastValueChange>>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Self, LatestFeed<BridgeReleaseUploadTransfer>) {
        Self::feed_transfers(
            source,
            |value| match value {
                BridgeTransfersFastValue::ReleaseUpload { transfer } => transfer,
                other => panic!("A release upload feed delivered {other:?}"),
            },
            on_error,
            cx,
        )
    }
}

impl LatestStream<BridgeUploadTransfer> {
    /// The files being sent together, while any is.
    pub fn upload_total(
        source: Arc<impl FastStream<Change = BridgeTransfersFastValueChange>>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Self, LatestFeed<BridgeUploadTransfer>) {
        Self::feed_transfers(
            source,
            |value| match value {
                BridgeTransfersFastValue::UploadTotal { transfer } => transfer,
                other => panic!("An upload total feed delivered {other:?}"),
            },
            on_error,
            cx,
        )
    }
}

impl LatestStream<f64> {
    /// The share of each file in flight its object has moved, by file id.
    pub fn file_shares(
        source: Arc<impl FastStream<Change = BridgeTransfersFastValueChange>>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Self, LatestFeed<f64>) {
        Self::feed_transfers(
            source,
            |value| match value {
                BridgeTransfersFastValue::FileShare { fraction } => fraction,
                other => panic!("A file share feed delivered {other:?}"),
            },
            on_error,
            cx,
        )
    }

    /// The share of each Activity line's batch bytes done, by the line's number as decimal text
    /// (`BridgeActivityLine`).
    pub fn activity_bars(
        source: Arc<impl FastStream<Change = BridgeFastValueChange>>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Self, LatestFeed<f64>) {
        Self::feed(
            source,
            |change| {
                let share = change.value.map(|value| match value {
                    BridgeFastValue::BatchShare { fraction } => fraction,
                    other => panic!("The Activity bar feed delivered {other:?}"),
                });
                (change.key, share)
            },
            on_error,
            cx,
        )
    }
}

impl LatestStream<BridgeDownloadTransferProgress> {
    /// Each downloading release's bytes and rate, by release id.
    pub fn downloads(
        source: Arc<impl FastStream<Change = BridgeTransfersFastValueChange>>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Self, LatestFeed<BridgeDownloadTransferProgress>) {
        Self::feed_transfers(
            source,
            |value| match value {
                BridgeTransfersFastValue::Download { progress } => progress,
                other => panic!("A download feed delivered {other:?}"),
            },
            on_error,
            cx,
        )
    }
}

impl LatestStream<BridgeMoveToThisDeviceProgress> {
    /// How far each release moving to this device has downloaded, by release id.
    pub fn moves_to_this_device(
        source: Arc<impl FastStream<Change = BridgeTransfersFastValueChange>>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Self, LatestFeed<BridgeMoveToThisDeviceProgress>) {
        Self::feed_transfers(
            source,
            |value| match value {
                BridgeTransfersFastValue::MoveToThisDevice { progress } => progress,
                other => panic!("A move feed delivered {other:?}"),
            },
            on_error,
            cx,
        )
    }
}

impl LatestStream<u8> {
    /// Each exporting release's percent, by release id.
    pub fn export_percents(
        source: Arc<impl FastStream<Change = BridgeTransfersFastValueChange>>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Self, LatestFeed<u8>) {
        Self::feed_transfers(
            source,
            |value| match value {
                BridgeTransfersFastValue::ExportPercent { percent } => percent,
                other => panic!("An export percent feed delivered {other:?}"),
            },
            on_error,
            cx,
        )
    }
}

impl LatestStream<u32> {
    /// How far through its step each running import is, by candidate key.
    pub fn import_percents(
        source: Arc<impl FastStream<Change = BridgeImportFastValueChange>>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Self, LatestFeed<u32>) {
        Self::feed(
            source,
            |change| {
                let percent = change.value.map(|value| match value {
                    BridgeImportFastValue::ImportPercent { percent } => percent,
                    other => panic!("An import percent feed delivered {other:?}"),
                });
                (change.key, percent)
            },
            on_error,
            cx,
        )
    }
}

impl LatestStream<BridgeSelectionActionProgress> {
    /// How far a bulk action over an import list's selection has got, while it runs.
    pub fn bulk_action_progress(
        source: Arc<impl FastStream<Change = BridgeImportFastValueChange>>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Self, LatestFeed<BridgeSelectionActionProgress>) {
        Self::feed(
            source,
            |change| {
                let progress = change.value.map(|value| match value {
                    BridgeImportFastValue::SelectionActionProgress { progress } => progress,
                    other => panic!("A selection action feed delivered {other:?}"),
                });
                (change.key, progress)
            },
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
