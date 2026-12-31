//! Whether the playing track waits on storage, for playback, which shows a
//! load of that track waiting on storage while it does.
//!
//! Coven tells a read that fetches from storage how many of the read's bytes
//! are here each time that grows. It tells nothing of a read it serves from
//! this device's own copy or the cache, nor of one that waits: for a
//! connection to storage that is coming, or behind another read of the file or
//! coven's own read-ahead. A file whose fetch was lost waits on storage until a
//! later one brings bytes, also between two tries (`storage_tries`).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use tokio::sync::watch;

/// The playing track and the buffers of the files it reads: the reads those
/// buffers run are the playing track's.
struct Foreground {
    buffer_ids: Vec<u64>,
    track_id: String,
}

/// What a track waits on storage for, from the least to the most.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum StorageWaitFor {
    /// A read of a stored file, which coven hasn't said fetches: coven may
    /// serve it from the cache.
    Read,
    /// A read that fetches from storage, or waits for a connection to it.
    Fetch,
    /// The next try of a fetch that was lost: storage can't be reached, as far
    /// as the reads can tell, since no byte came after it.
    LostFetch,
}

/// The playing track, waiting on storage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageWait {
    pub track_id: String,
    pub waits_for: StorageWaitFor,
}

impl StorageWait {
    /// Whether the track waits for bytes to come from storage, which the
    /// person sees, rather than for a read that the cache may serve.
    pub fn is_for_a_fetch(&self) -> bool {
        self.waits_for >= StorageWaitFor::Fetch
    }
}

struct WaitsState {
    foreground: Option<Foreground>,
    /// The buffer that waits and what for, for each running read of a stored
    /// file and each file whose fetch was lost, by the id its [`StorageMark`]
    /// ends it by.
    waits: HashMap<u64, (u64, StorageWaitFor)>,
    next_wait: u64,
}

/// The waits on storage of every buffer, and from them the playing track's,
/// written to a watch each time it changes.
struct StorageWaits {
    state: Mutex<WaitsState>,
    tx: watch::Sender<Option<StorageWait>>,
}

impl StorageWaits {
    fn lock(&self) -> std::sync::MutexGuard<'_, WaitsState> {
        self.state.lock().expect("storage waits lock poisoned")
    }

    fn next_id(&self) -> u64 {
        let mut state = self.lock();
        let id = state.next_wait;
        state.next_wait += 1;
        id
    }

    /// The read whose wait `id` names fetches from storage, or waits for a
    /// connection to it.
    fn fetches(&self, id: u64) {
        self.change(|state| {
            if let Some((_, waits_for)) = state.waits.get_mut(&id) {
                *waits_for = StorageWaitFor::Fetch;
            }
        });
    }

    /// `buffer_id` waits on storage, for the reason `id` names.
    fn wait(&self, id: u64, buffer_id: u64, waits_for: StorageWaitFor) {
        self.change(|state| {
            state.waits.insert(id, (buffer_id, waits_for));
        });
    }

    fn end_wait(&self, id: u64) {
        self.change(|state| {
            state.waits.remove(&id);
        });
    }

    /// Apply `edit`, then write the wait it leaves when that differs from the
    /// one written.
    fn change(&self, edit: impl FnOnce(&mut WaitsState)) {
        let mut state = self.lock();
        edit(&mut state);
        let waiting = waiting_on_storage(&state);
        self.tx.send_if_modified(|current| {
            if *current == waiting {
                return false;
            }
            *current = waiting;
            true
        });
    }
}

/// The playing track, while it waits on storage.
fn waiting_on_storage(state: &WaitsState) -> Option<StorageWait> {
    let foreground = state.foreground.as_ref()?;
    state
        .waits
        .values()
        .filter(|(buffer_id, _)| foreground.buffer_ids.contains(buffer_id))
        .map(|(_, waits_for)| *waits_for)
        .max()
        .map(|waits_for| StorageWait { track_id: foreground.track_id.clone(), waits_for })
}

/// Whether the person listens to what playback reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Listened {
    /// Whether playback plays, or will once it has audio.
    now: bool,
    /// How many times it began to.
    plays: u64,
}

/// The playing track with the storage reads of every buffer. Beside them,
/// whether the person listens, which decides whether a lost fetch is asked for
/// again.
pub(crate) struct StorageFetches {
    waits: Arc<StorageWaits>,
    listened: watch::Sender<Listened>,
}

impl StorageFetches {
    pub(crate) fn new() -> Self {
        Self {
            waits: Arc::new(StorageWaits {
                state: Mutex::new(WaitsState {
                    foreground: None,
                    waits: HashMap::new(),
                    next_wait: 0,
                }),
                tx: watch::Sender::new(None),
            }),
            listened: watch::Sender::new(Listened::default()),
        }
    }

    /// Say whether the person listens to playback now.
    pub(crate) fn set_listened(&self, now: bool) {
        self.listened.send_if_modified(|listened| {
            let changed = listened.now != now;
            listened.now = now;
            listened.plays += u64::from(changed && now);
            changed
        });
    }

    /// A watch of whether the person listens to playback.
    pub(crate) fn listened(&self) -> ListenedWatch {
        ListenedWatch { rx: self.listened.subscribe(), _tx: self.listened.clone() }
    }

    /// A watch of the playing track while it waits on storage.
    pub(crate) fn subscribe(&self) -> StorageFetchWatch {
        StorageFetchWatch { rx: self.waits.tx.subscribe(), _tx: self.waits.tx.clone() }
    }

    /// Make `track_id`, reading from `buffer_ids`, the playing track.
    pub(crate) fn set_foreground(&self, buffer_ids: Vec<u64>, track_id: &str) {
        self.waits.change(|state| {
            state.foreground = Some(Foreground { buffer_ids, track_id: track_id.to_string() })
        });
    }

    /// Whether `buffer_id` is one the playing track reads from.
    pub(crate) fn is_foreground(&self, buffer_id: u64) -> bool {
        self.waits
            .lock()
            .foreground
            .as_ref()
            .is_some_and(|foreground| foreground.buffer_ids.contains(&buffer_id))
    }

    /// Where a read of a stored file into `buffer_id` hears from coven that it
    /// fetches from storage. The buffer waits on storage from now until the
    /// returned read is dropped: for a fetch from its start when coven has
    /// said that one `fetched` from the file's stream, since the read then
    /// waits behind that one or behind coven's own read-ahead.
    pub(crate) fn read(&self, buffer_id: u64, fetched: bool) -> FetchProgress {
        let id = self.waits.next_id();
        let from_start = if fetched { StorageWaitFor::Fetch } else { StorageWaitFor::Read };
        self.waits.wait(id, buffer_id, from_start);
        let waits = self.waits.clone();
        FetchProgress::new(
            move || waits.fetches(id),
            Some(StorageMark { waits: self.waits.clone(), id }),
        )
    }

    /// Say that `buffer_id` waits on storage after a lost fetch, until the
    /// returned mark is dropped.
    pub(crate) fn lost(&self, buffer_id: u64) -> StorageMark {
        let id = self.waits.next_id();
        self.waits.wait(id, buffer_id, StorageWaitFor::LostFetch);
        StorageMark { waits: self.waits.clone(), id }
    }
}

/// A watch of whether the playing track waits on storage. It keeps the end
/// that sends to it, so its channel stays open while it exists.
pub struct StorageFetchWatch {
    rx: watch::Receiver<Option<StorageWait>>,
    _tx: watch::Sender<Option<StorageWait>>,
}

impl StorageFetchWatch {
    /// The playing track while it waits on storage; `None` otherwise. Reading
    /// it leaves the value unseen, so [`Self::changed`] still returns for it.
    pub fn waiting(&self) -> Option<StorageWait> {
        self.rx.borrow().clone()
    }

    /// Wait until the wait differs from the one last seen, and mark it seen.
    pub async fn changed(&mut self) {
        self.rx.changed().await.expect("the watch keeps the end that sends to it");
    }
}

/// A watch of whether the person listens to playback. It keeps the end that
/// sends to it, so its channel stays open while it exists.
#[derive(Clone)]
pub(crate) struct ListenedWatch {
    rx: watch::Receiver<Listened>,
    _tx: watch::Sender<Listened>,
}

impl ListenedWatch {
    /// Return once the person presses Play.
    pub(crate) async fn play_pressed(&self) {
        let plays = self.rx.borrow().plays;
        self.wait_for(|listened| listened.plays != plays).await;
    }

    /// Return once the person pauses, or did and pressed Play again.
    pub(crate) async fn interrupted(&self) {
        let plays = self.rx.borrow().plays;
        self.wait_for(|listened| !listened.now || listened.plays != plays).await;
    }

    /// Return once the person listens, at once when they do now.
    pub(crate) async fn listening(&self) {
        self.wait_for(|listened| listened.now).await;
    }

    async fn wait_for(&self, met: impl FnMut(&Listened) -> bool) {
        let mut rx = self.rx.clone();
        rx.wait_for(met).await.map(drop).expect("the watch keeps the end that sends to it");
    }
}

/// Counts a buffer as waiting on storage until this is dropped.
pub(crate) struct StorageMark {
    waits: Arc<StorageWaits>,
    id: u64,
}

impl Drop for StorageMark {
    fn drop(&mut self) {
        self.waits.end_wait(self.id);
    }
}

/// What coven tells of one read's bytes while the read runs.
pub(crate) struct FetchProgress {
    progress: coven::ReadProgress,
    /// How many of the read's bytes are here: `None` until the read fetches
    /// from storage, then the count it starts from, then each one after it.
    here: watch::Receiver<Option<u64>>,
    /// The wait on storage that a read of playback's counts as.
    mark: Option<StorageMark>,
}

impl FetchProgress {
    /// Hears of a read that playback doesn't wait for.
    pub(crate) fn unwatched() -> Self {
        Self::new(|| {}, None)
    }

    /// Hears of one read and calls `also` each time.
    fn new(also: impl Fn() + Send + Sync + 'static, mark: Option<StorageMark>) -> Self {
        let (tx, here) = watch::channel(None);
        let progress = coven::ReadProgress::new(move |count| {
            also();
            tx.send_replace(Some(count));
        });
        Self { progress, here, mark }
    }

    /// What a read of these tests' own brings, as `here` says.
    #[cfg(test)]
    pub(crate) fn of(here: &watch::Sender<Option<u64>>) -> Self {
        Self { progress: coven::ReadProgress::new(|_| {}), here: here.subscribe(), mark: None }
    }

    /// Where coven tells of the read.
    pub(crate) fn progress(&self) -> &coven::ReadProgress {
        &self.progress
    }

    /// The read waits for a connection to storage, as far as the time it takes
    /// tells.
    pub(crate) fn waits_for_storage(&self) {
        if let Some(mark) = &self.mark {
            mark.waits.fetches(mark.id);
        }
    }

    /// How many of the read's bytes are here once that differs from `count`,
    /// which is `None` until the read fetches from storage.
    pub(crate) async fn bytes_past(&self, count: Option<u64>) -> Option<u64> {
        let mut here = self.here.clone();
        let changed = here.wait_for(|here| *here != count).await.map(|here| *here);
        changed.expect("the progress keeps the closure that sends to it")
    }
}

#[cfg(test)]
#[path = "storage_fetch_tests.rs"]
mod tests;
