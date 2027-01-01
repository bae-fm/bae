//! Asking storage again for a file someone listens to, after its connection
//! broke.
//!
//! A fetch that fails for a reason another try can mend is lost, and so is one
//! whose file's stream hears of no byte for [`SILENCE`], or whose network
//! changed under it. The fill then drops the file's stream, and with it
//! whatever still hangs on the dead connection, and asks for the window again:
//! after a wait that grows while the fetches fail, and sooner when the way to
//! storage comes back or the person presses Play.
//!
//! coven runs the reads of one stream one after another and tells nothing of
//! one that waits, so the silence is the stream's: a byte for one read is news
//! for those behind it. Until coven told of a fetch or a read ended, nothing on
//! the stream has asked storage, so a read that waits does so for a connection
//! that is coming, which is no loss. Once a read ended, coven may read ahead by
//! itself, which it doesn't tell of, and the next read can wait behind that.

use crate::storage_fetch::{FetchProgress, ListenedWatch, StorageMark};
use bae_audio::sparse_buffer::{ReaderWaits, ShortRead};
use bae_store::live_results::LiveResults;
use bae_store::network::WayToStorage;
use bae_store::{DbError, ReleaseFileSource};
use std::future::Future;
use std::sync::Mutex;
use std::time::Duration;
use tokio::sync::watch;
use tracing::{info, warn};

/// How long a file's stream may hear of no byte before its fetches are lost.
const SILENCE: Duration = Duration::from_secs(10);

/// The longest wait before a fetch that failed is asked for again.
const LONGEST_WAIT: Duration = Duration::from_secs(5);

/// How long a client waits for bytes before its stream ends.
const CLIENT_PATIENCE: Duration = Duration::from_secs(30);

/// Why a fill can read no more of its file.
#[derive(Debug, thiserror::Error)]
pub(crate) enum ReadFailure {
    #[error(transparent)]
    Short(#[from] ShortRead),
    #[error(transparent)]
    Store(#[from] DbError),
}

/// Why a fetch that is asked for again brought no bytes.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Lost {
    #[error("no byte came for {SILENCE:?}")]
    Silent,
    #[error("the network changed during the fetch")]
    NetworkChanged,
    #[error("the person pressed Play during a try that had brought no byte")]
    PlayPressed,
    #[error(transparent)]
    Failed(DbError),
}

/// What ended the reading of one stream of a file whose lost fetches are asked
/// for again.
#[derive(Debug, thiserror::Error)]
pub(crate) enum FetchError {
    #[error(transparent)]
    Lost(#[from] Lost),
    #[error(transparent)]
    Failed(#[from] ReadFailure),
}

impl From<ShortRead> for FetchError {
    fn from(short: ShortRead) -> Self {
        Self::Failed(short.into())
    }
}

impl From<DbError> for FetchError {
    fn from(error: DbError) -> Self {
        if mends(&error) {
            Self::Lost(Lost::Failed(error))
        } else {
            Self::Failed(error.into())
        }
    }
}

/// Whether another try can bring the bytes that `error` kept away. Of storage's
/// failures these are the connection's, which names a server that failed too,
/// a computer that keeps the library and sleeps or can't serve it now, and a
/// copy the way to the device damaged. A refusal, a full account, a
/// provider that asks for fewer requests, a missing file, and a failure of this
/// device's disk or database stay as they are until someone changes them or a
/// time passes that no listener waits out.
fn mends(error: &DbError) -> bool {
    let DbError::FileRead(error) = error else { return false };
    matches!(
        &**error,
        coven::FileReadError::Storage(error) if matches!(
            error.failure(),
            coven::StorageFailure::Network
                | coven::StorageFailure::Corrupted
                | coven::StorageFailure::ComputerNotReached
                | coven::StorageFailure::ComputerUnavailable
        )
    )
}

/// The changes of the way to storage since a fill began to follow it.
#[derive(Debug, Clone, Copy, Default)]
struct WayChanges {
    /// How many times the network changed.
    network: u64,
    /// How many times the way came back: the network became usable, or
    /// coven's pass reached storage after one that didn't.
    returns: u64,
}

impl WayChanges {
    /// The way went from `before` to `now`.
    fn count(&mut self, before: WayToStorage, now: WayToStorage) {
        let network = (before.network_usable, before.network_metered)
            != (now.network_usable, now.network_metered);
        let returned = (before.network_usable == Some(false) && now.network_usable != Some(false))
            || (before.offline && !now.offline);
        self.network += u64::from(network);
        self.returns += u64::from(returned);
    }
}

/// Counts each change of the way to storage that `way` reads into `changes`,
/// for as long as the fill it runs beside.
async fn count_changes(
    mut way: LiveResults<coven::LiveQuery<WayToStorage, DbError>>,
    changes: &watch::Sender<WayChanges>,
) -> std::convert::Infallible {
    let mut last: Option<WayToStorage> = None;
    while let Some(read) = way.next().await {
        let now = match read {
            Ok(now) => now,
            Err(error) => {
                warn!("the way to storage couldn't be read: {error}");
                continue;
            }
        };
        if let Some(before) = last.replace(now) {
            changes.send_modify(|changes| changes.count(before, now));
        }
    }
    std::future::pending().await
}

/// Whether the file's open stream has asked storage for bytes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
enum Asked {
    /// No: its first read runs, and coven hasn't told that it fetches.
    #[default]
    No,
    /// coven may have: a read ended, and coven reads ahead by itself after
    /// one.
    Perhaps,
    /// coven told of a fetch.
    Yes,
}

/// What the reads of the file heard from coven.
#[derive(Debug, Clone, Copy, Default)]
struct News {
    /// Whether the open stream reads a file in storage.
    stored: bool,
    asked: Asked,
    /// How many times a read heard something, over all the file's streams.
    heard: u64,
    /// How many of those times bytes came.
    brought: u64,
}

/// Where a file's fetches stand.
#[derive(Default)]
struct Standing {
    /// How many were lost since one brought bytes.
    lost: u32,
    /// Says that the file waits on storage since then, between the tries too.
    waits: Option<StorageMark>,
    /// The times the way had come back when the last try began.
    returns: u64,
}

/// The tries of one fill for its file's bytes.
pub(crate) struct StorageTries {
    changes: watch::Sender<WayChanges>,
    /// Whether someone listens to what the fill reads; `None` for a stream
    /// whose client listens for as long as the stream is open.
    listened: Option<ListenedWatch>,
    clock: coven::ClockRef,
    news: watch::Sender<News>,
    standing: Mutex<Standing>,
}

impl StorageTries {
    /// The tries of a fill that reads for `listened`, timed by `clock`.
    pub(crate) fn new(clock: coven::ClockRef, listened: Option<ListenedWatch>) -> Self {
        Self {
            changes: watch::Sender::new(WayChanges::default()),
            listened,
            clock,
            news: watch::Sender::new(News::default()),
            standing: Mutex::new(Standing::default()),
        }
    }

    /// What `read` makes of where the fetches stand, which it may change.
    fn with_standing<T>(&self, read: impl FnOnce(&mut Standing) -> T) -> T {
        read(&mut self.standing.lock().expect("a fill's standing changes in single steps"))
    }

    /// Run `filling`, whose fetches these tries are, while following the way
    /// to storage that `release_files` tells of. `None` when a client's read
    /// has waited [`CLIENT_PATIENCE`] for bytes of a stored file, by the
    /// buffer's `waits`, which drops `filling`.
    pub(crate) async fn during<T>(
        &self,
        release_files: &dyn ReleaseFileSource,
        waits: ReaderWaits,
        filling: impl Future<Output = T>,
    ) -> Option<T> {
        tokio::select! {
            filled = filling => Some(filled),
            never = count_changes(release_files.way_to_storage(), &self.changes) => match never {},
            () = self.client_gives_up(waits) => None,
        }
    }

    /// Return once a client's read has waited [`CLIENT_PATIENCE`] in which
    /// storage brought no byte of a stored file, over however many tries. The
    /// bytes the buffer has reach the client without a wait. A listener of
    /// playback's is playback's to wait with.
    async fn client_gives_up(&self, mut waits: ReaderWaits) {
        if self.listened.is_some() {
            return std::future::pending().await;
        }
        loop {
            waits.begun().await;
            let mut news = self.news.subscribe();
            let brought = news.borrow().brought;
            let given_up = async {
                self.clock.deadline(CLIENT_PATIENCE).await;
                let mut news = self.news.subscribe();
                news.wait_for(|news| news.stored).await.map(drop).expect(SELF_KEPT);
            };
            tokio::select! {
                () = waits.over() => {}
                _ = news.wait_for(|news| news.brought != brought) => {}
                () = given_up => return,
            }
        }
    }

    /// The file has a new stream, which reads a file in storage when `stored`.
    pub(crate) fn begin_stream(&self, stored: bool) {
        self.news.send_modify(|news| {
            news.stored = stored;
            news.asked = Asked::No;
        });
    }

    /// Whether coven told of a fetch by the file's open stream.
    pub(crate) fn stream_fetched(&self) -> bool {
        self.news.borrow().asked == Asked::Yes
    }

    /// coven told that a read fetches, with `brought` more of its bytes here
    /// or none yet.
    fn heard_of_a_fetch(&self, brought: bool) {
        self.news.send_modify(|news| {
            news.asked = Asked::Yes;
            news.heard += 1;
            news.brought += u64::from(brought);
        });
        if brought {
            self.storage_answers();
        }
    }

    /// A read ended with its bytes, from the cache or from storage.
    fn read_ended(&self) {
        self.news.send_modify(|news| {
            news.asked = news.asked.max(Asked::Perhaps);
            news.heard += 1;
            news.brought += 1;
        });
        self.storage_answers();
    }

    /// The file has bytes again, so none of its fetches counts as lost.
    fn storage_answers(&self) {
        self.with_standing(|standing| {
            standing.lost = 0;
            standing.waits = None;
        });
    }

    /// The bytes of `read`, a read of the stored file's open stream, unless the
    /// read is lost first. coven tells `progress` of the read.
    pub(crate) async fn unless_lost(
        &self,
        read: impl Future<Output = Result<Vec<u8>, coven::FileReadError>>,
        progress: &FetchProgress,
    ) -> Result<Vec<u8>, FetchError> {
        let mut changes = self.changes.subscribe();
        let mut network = changes.borrow().network;
        let mut stream = self.news.subscribe();
        let mut count = None;
        // Whether playback was told that the read waits for a connection.
        let mut shown = false;
        let played = self.play_pressed();
        tokio::pin!(read, played);
        loop {
            let news = *stream.borrow_and_update();
            // Play leaves a read that brings bytes alone, and starts a new try
            // in place of one that has brought none.
            let unanswered = self.with_standing(|standing| standing.lost > 0);
            tokio::select! {
                biased;
                read = &mut read => {
                    let bytes = read.map_err(DbError::from)?;
                    self.read_ended();
                    return Ok(bytes);
                }
                now = progress.bytes_past(count) => {
                    self.heard_of_a_fetch(count.is_some() && now > count);
                    count = now;
                }
                _ = changes.wait_for(|changes| changes.network != network) => {
                    if news.asked > Asked::No {
                        return Err(Lost::NetworkChanged.into());
                    }
                    network = self.changes.borrow().network;
                }
                () = &mut played, if unanswered => return Err(Lost::PlayPressed.into()),
                _ = stream.wait_for(|now| now.heard != news.heard) => {}
                () = async { self.clock.deadline(SILENCE).await }, if news.asked > Asked::No || !shown => {
                    if news.asked > Asked::No {
                        return Err(Lost::Silent.into());
                    }
                    // The cache answers sooner, so the read waits for a
                    // connection.
                    progress.waits_for_storage();
                    shown = true;
                }
            }
        }
    }

    /// Return once the person presses Play, for a file whose listener can
    /// pause.
    async fn play_pressed(&self) {
        match &self.listened {
            Some(listened) => listened.play_pressed().await,
            None => std::future::pending().await,
        }
    }

    /// A fetch was `lost`, so the file waits on storage, which the
    /// mark that `mark` makes says until a fetch brings bytes. Return once the
    /// next try is due: at once after a silence or a change of the network,
    /// and after a wait when the fetch failed, unless the way to storage came
    /// back meanwhile. While nobody listens, the next try is due when the
    /// person presses Play. `needed` tells coven that the person needs storage,
    /// as the file begins to wait for it and at each press of Play.
    pub(crate) async fn next(
        &self,
        lost: &Lost,
        mark: impl FnOnce() -> Option<StorageMark>,
        needed: impl Fn(),
    ) {
        let (tried, seen) = self.with_standing(|standing| {
            standing.lost += 1;
            if standing.waits.is_none() {
                standing.waits = mark();
            }
            (standing.lost, standing.returns)
        });
        if tried == 1 || matches!(lost, Lost::PlayPressed) {
            needed();
        }
        let wait = match lost {
            Lost::Failed(_) => Duration::from_secs(u64::from(tried)).min(LONGEST_WAIT),
            Lost::Silent | Lost::NetworkChanged | Lost::PlayPressed => Duration::ZERO,
        };
        info!("a fetch from storage was lost, try {tried} comes in {wait:?}: {lost}");
        let mut changes = self.changes.subscribe();
        let due = async {
            tokio::select! {
                _ = changes.wait_for(|changes| changes.returns != seen) => {}
                () = self.clock.wait_out(wait) => {}
            }
        };
        match &self.listened {
            None => due.await,
            Some(listened) => tokio::select! {
                biased;
                () = listened.interrupted() => {
                    listened.listening().await;
                    needed();
                }
                () = due => {}
            },
        }
        let returns = self.changes.borrow().returns;
        self.with_standing(|standing| standing.returns = returns);
    }
}

/// Why a watch of the tries' own stays open.
const SELF_KEPT: &str = "the tries keep the sender";

#[cfg(test)]
#[path = "storage_tries_tests.rs"]
mod tests;
