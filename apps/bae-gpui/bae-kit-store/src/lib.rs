//! Live query subscriptions, fast values and the records the stores read.

mod album_detail;
mod download_store;
mod import_progress;
mod latest_values;
mod library_progress;
mod outbox_store;
mod recorded;
mod screen_subscription;
mod track_buffered;
mod transfer_stream;

pub use album_detail::{AlbumDetail, ReleaseDetail, ReleaseSummary, Track, TrackGroup};
pub use download_store::{DownloadFeeds, DownloadStore};
pub use import_progress::{follow_import_progress, follow_selection_action};
pub use latest_values::{LatestFeed, LatestStream, ValueFollowing};
pub use library_progress::{LibraryProgress, ProgressStep};
pub use outbox_store::{OutboxFeeds, OutboxStore};
pub use recorded::{PendingAnswer, Recorded, UnansweredCount};
pub use screen_subscription::{Delivery, ScreenSubscription, SubscriptionEnd};
pub use track_buffered::follow_track_buffered;
pub use transfer_stream::follow_transfer;

pub use bae_gpui_bae_kit::BridgePlaybackContext as QueuePlaybackContext;

#[derive(Clone, Debug, PartialEq)]
pub struct SearchResults {
    pub query: String,
    pub results: bae_gpui_bae_kit::BridgeSearchResults,
}

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeError, BridgeFastValueChange, BridgeMembersView, BridgeStorageSetupChange,
    BridgeStorageSetupStream, FastValueStream, MembersViewSubscription,
};

pub trait PulledSubscription: Send + Sync + 'static {
    type Value: 'static;

    fn next(self: Arc<Self>) -> impl Future<Output = Result<Self::Value, BridgeError>> + Send;
    fn cancel(self: Arc<Self>) -> impl Future<Output = Result<(), BridgeError>> + Send;
}

impl PulledSubscription for MembersViewSubscription {
    type Value = BridgeMembersView;

    fn next(self: Arc<Self>) -> impl Future<Output = Result<Self::Value, BridgeError>> + Send {
        MembersViewSubscription::next(self)
    }

    fn cancel(self: Arc<Self>) -> impl Future<Output = Result<(), BridgeError>> + Send {
        MembersViewSubscription::cancel(self)
    }
}

type Pull<T> = Pin<Box<dyn Future<Output = Result<T, BridgeError>> + Send>>;

/// A pull source with the record shape the reader uses.
pub struct PulledValues<T> {
    next: Box<dyn Fn() -> Pull<T> + Send + Sync>,
    cancel: Box<dyn Fn() -> Pull<()> + Send + Sync>,
}

impl<T: 'static> PulledValues<T> {
    pub fn new<Next, Cancel>(
        next: impl Fn() -> Next + Send + Sync + 'static,
        cancel: impl Fn() -> Cancel + Send + Sync + 'static,
    ) -> Arc<Self>
    where
        Next: Future<Output = Result<T, BridgeError>> + Send + 'static,
        Cancel: Future<Output = Result<(), BridgeError>> + Send + 'static,
    {
        Arc::new(Self {
            next: Box::new(move || Box::pin(next())),
            cancel: Box::new(move || Box::pin(cancel())),
        })
    }

    pub fn map<S: PulledSubscription>(
        source: Arc<S>,
        convert: impl Fn(S::Value) -> T + Send + Sync + 'static,
    ) -> Arc<Self> {
        let convert = Arc::new(convert);
        let cancel = source.clone();
        Self::new(
            move || {
                let pull = source.clone().next();
                let convert = convert.clone();
                async move { pull.await.map(|value| convert(value)) }
            },
            move || cancel.clone().cancel(),
        )
    }
}

/// This source uses its original subscription's cancellation and pull order.
impl<T: 'static> PulledSubscription for PulledValues<T> {
    type Value = T;

    async fn next(self: Arc<Self>) -> Result<T, BridgeError> {
        (self.next)().await
    }

    async fn cancel(self: Arc<Self>) -> Result<(), BridgeError> {
        (self.cancel)().await
    }
}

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
