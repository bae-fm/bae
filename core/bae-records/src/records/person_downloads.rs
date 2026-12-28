//! Downloading the data of the queued people (§2.3, "A person's data"), from
//! the library's opening to its closing: one person at a time, in the queue's
//! order, except that a person whose page someone has open comes first, and
//! then the people credited on a release whose details someone looks at.
//! Opening a person's page queues them. Beside them runs the reading of the
//! albums and works the catalogs list for the people whose pages open
//! (`artist_list_downloads`), and the covers of those the library lacks are
//! fetched and kept here (`catalog_covers`).
//!
//! The catalogs admit a download's calls behind every call a person waits for,
//! and ahead of the rest while someone awaits its person. A download that a
//! source kept something back from, or that failed, waits out a backoff that
//! doubles each time, on the clock it is given, while the others go on.
//! Opening the library asks again at once, as does opening the person's page.
//! Nobody is asked about while the device has no usable network. The queue
//! records each wait, which the Activity panel shows.

use super::artist_list_downloads::ListWorker;
use super::lacked_downloads::{LackedPageLookedAt, LackedWorker, ShownLackedPages};
use super::person_download_queue::{QueuedDownload, Turn};
use super::Records;
use bae_catalogs::person_fill::{FetchedPerson, PersonFetcher, PictureImages};
use bae_catalogs::providers::{Awaiting, CatalogSession};
use bae_catalogs::rate_limiter::{CallClass, CallPriority, CallWork};
use bae_diagnostics::{CategorizedError, Diagnostics, OwnedTasks};
use bae_store::live_results::LiveResults;
use bae_store::DbError;
use bae_util::retry::RetryPolicy;
use bae_util::task_failure::caught;
use bae_util::timestamp::StoredTimestamp as _;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;
use std::time::{Duration, SystemTime};
use tokio::sync::{mpsc, watch};
use tokio_util::sync::CancellationToken;

/// The waits before a person is asked about again: a minute after the first
/// failure, and twice as long after each one after it, up to an hour.
pub(super) const RETRY: RetryPolicy =
    RetryPolicy::exponential(u32::MAX, Duration::from_secs(60), Duration::from_secs(60 * 60));

/// Why this device has no catalog session now.
#[derive(Debug, thiserror::Error)]
pub enum DownloadSessionError {
    /// The device's preferences could not be read.
    #[error(transparent)]
    Preferences(#[from] DbError),
    /// The keychain could not be read.
    #[error(transparent)]
    Keyring(CategorizedError),
}

/// What a download asks with, which the library's composition root answers
/// from the parts of the library it opens.
#[async_trait::async_trait]
pub trait DownloadSources: Send + Sync {
    /// The catalogs as this device may ask them now.
    async fn session(&self) -> Result<CatalogSession, DownloadSessionError>;

    /// The library's languages, canonical tags in the library's order.
    async fn languages(&self) -> Result<Vec<String>, DbError>;

    /// A new piece of work, which one download's calls are part of.
    fn new_work(&self) -> CallWork;

    /// Say which of the work `by` names a person awaits now, so that the
    /// catalogs admit its calls ahead of the others'.
    fn await_work(&self, by: Awaiting, works: &BTreeSet<CallWork>);

    /// Return once MusicBrainz keeps a call of `work` waiting by turning
    /// everyone away, with `waiting`, or once it no longer does, without.
    async fn musicbrainz_held_up(&self, work: CallWork, waiting: bool);
}

/// What someone looks at now, each by the key of the guard that says so. The
/// keys grow in the order they are given out.
#[derive(Default)]
pub(super) struct LookedAt {
    next_key: u64,
    releases: BTreeMap<u64, String>,
    /// The people whose pages are open, by keys that grow as pages open.
    pub(super) pages: BTreeMap<u64, String>,
}

impl LookedAt {
    fn new_key(&mut self) -> u64 {
        self.next_key += 1;
        self.next_key
    }

    /// The releases looked at, each once.
    fn releases(&self) -> Vec<String> {
        self.releases.values().collect::<BTreeSet<_>>().into_iter().cloned().collect()
    }

    /// The people whose pages are open, the page opened last first.
    fn pages(&self) -> Vec<String> {
        self.pages.values().rev().cloned().collect()
    }
}

/// Says which release someone looks at the details of while it lives, so that
/// the people the release credits download first.
pub struct ReleaseLookedAt {
    looked_at: watch::Sender<LookedAt>,
    key: u64,
}

impl ReleaseLookedAt {
    /// The release looked at is now `release_id`, or none.
    pub fn at(&self, release_id: Option<&str>) {
        self.looked_at.send_if_modified(|looked_at| match release_id {
            Some(release_id) => {
                looked_at.releases.insert(self.key, release_id.to_string()).as_deref()
                    != Some(release_id)
            }
            None => looked_at.releases.remove(&self.key).is_some(),
        });
    }
}

impl Drop for ReleaseLookedAt {
    fn drop(&mut self) {
        self.at(None);
    }
}

/// Says that a person's page is open while it lives, so that their data
/// downloads first.
pub struct OpenPersonPage {
    looked_at: watch::Sender<LookedAt>,
    key: u64,
}

impl Drop for OpenPersonPage {
    fn drop(&mut self) {
        self.looked_at.send_if_modified(|looked_at| looked_at.pages.remove(&self.key).is_some());
    }
}

/// The downloads of the data of the library's people, which run while the
/// library is open.
#[derive(Clone)]
pub struct PersonDownloads {
    looked_at: watch::Sender<LookedAt>,
    /// Tells the worker of each person whose page opens.
    opened: mpsc::UnboundedSender<String>,
    /// The workers, which closing the library ends and waits for.
    tasks: OwnedTasks,
    /// Where a catalog's cover is fetched, and what keeps it.
    covers: super::catalog_covers::CatalogCovers,
    /// Tells which lacked page each view of them shows, to the reads of the lacked albums
    /// and works whose pages are open.
    lacked_pages: ShownLackedPages,
}

impl PersonDownloads {
    /// Start downloading on `runtime`, until `closing` is cancelled or
    /// [`Self::close`] ends it, once the waits the last opening left are
    /// gone. The downloads ask through `sources`, fetch pictures through
    /// `images` and wait on `clock` before another try.
    pub async fn start(
        records: Records,
        sources: Arc<dyn DownloadSources>,
        images: Arc<dyn PictureImages>,
        diagnostics: Diagnostics,
        clock: coven::ClockRef,
        runtime: tokio::runtime::Handle,
        closing: CancellationToken,
    ) -> Result<Self, DbError> {
        records.forget_download_waits().await?;
        records.read_every_list_now().await?;
        let looked_at = watch::Sender::new(LookedAt::default());
        let (opened, opens) = mpsc::unbounded_channel();
        let tasks = OwnedTasks::new(diagnostics.clone(), runtime, closing);
        let covers = super::catalog_covers::CatalogCovers::new(
            records.clone(),
            images.clone(),
            diagnostics.clone(),
        );
        let (lacked_pages, shown) = mpsc::unbounded_channel();
        let lacked = LackedWorker::new(
            records.clone(),
            sources.clone(),
            diagnostics.clone(),
            clock.clone(),
            tasks.clone(),
            shown,
        );
        let lists = ListWorker::new(
            records.clone(),
            sources.clone(),
            diagnostics.clone(),
            clock.clone(),
            looked_at.subscribe(),
            tasks.stop_token(),
        );
        let worker = Worker {
            looked_at: looked_at.subscribe(),
            opens,
            unqueued: HashMap::new(),
            stop: tasks.stop_token(),
            failures: HashMap::new(),
            stalls: 0,
            online: true,
            records,
            sources,
            images,
            diagnostics,
            clock,
        };
        // A panic in one person's download fails that download alone, so what
        // reaches here is a panic in the worker's own reads of the queue:
        // reported, and the queue then waits until the library opens again.
        tasks
            .spawn_to_end("download people's data", worker.run(), |_| {})
            .expect("downloads being started have not closed");
        tasks
            .spawn_to_end("read catalog artists' lists", lists.run(), |_| {})
            .expect("downloads being started have not closed");
        tasks
            .spawn_to_end("read lacked pages", lacked.run(), |_| {})
            .expect("downloads being started have not closed");
        Ok(Self { looked_at, opened, tasks, covers, lacked_pages })
    }

    /// A guard for one view of a release's details, which names no release
    /// until [`ReleaseLookedAt::at`] does.
    pub fn looking_at_release(&self) -> ReleaseLookedAt {
        ReleaseLookedAt { looked_at: self.looked_at.clone(), key: self.new_view_key() }
    }

    /// The key of a new view of something, which wakes nothing.
    fn new_view_key(&self) -> u64 {
        let mut key = 0;
        self.looked_at.send_if_modified(|looked_at| {
            key = looked_at.new_key();
            false
        });
        key
    }

    /// The page of the person `person_id` is open until the guard drops. They
    /// are queued where their data is to download, asked about at once even
    /// though an earlier ask failed, and downloaded before anyone else. The
    /// lists of the records they link that are not saved fresh are queued
    /// too, and read before any other.
    pub fn open_person_page(&self, person_id: &str) -> OpenPersonPage {
        // Sent before the page is looked at, so that the worker which the look
        // wakes finds it.
        if self.opened.send(person_id.to_string()).is_err() {
            tracing::debug!("the downloads have ended, so {person_id}'s page asks for nothing");
        }
        let mut key = 0;
        self.looked_at.send_modify(|looked_at| {
            key = looked_at.new_key();
            looked_at.pages.insert(key, person_id.to_string());
        });
        OpenPersonPage { looked_at: self.looked_at.clone(), key }
    }

    /// A guard for one view of the pages of what the library lacks: bae reads what the page
    /// that [`LackedPageLookedAt::at`] names shows and keeps it, unless it keeps it already.
    pub fn looking_at_lacked_page(&self) -> LackedPageLookedAt {
        LackedPageLookedAt::new(self.lacked_pages.clone(), self.new_view_key())
    }

    /// The cover a catalog serves at `url` for an album the library lacks:
    /// the one the library keeps, else fetched and kept. `None` when the
    /// address serves no image.
    pub async fn catalog_cover(
        &self,
        url: &str,
        files: &coven::FileBudget,
    ) -> Result<Option<Vec<u8>>, super::catalog_covers::CatalogCoverError> {
        self.covers.cover(url, files).await
    }

    /// End the workers without waiting for them.
    pub fn stop(&self) {
        self.tasks.stop();
    }

    /// End the workers and wait for them to be gone, with any write they are
    /// in.
    pub async fn close(&self) {
        self.tasks.close().await;
    }
}

/// The wait before a person the queue could not be given is given to it again.
struct Retry {
    failures: u32,
    /// When the wait ends, by the clock's `elapsed`.
    due: Duration,
}

/// The newest entry of the queue to ask about now, followed to learn of a
/// person to download.
type Queue = LiveResults<coven::LiveQuery<Option<(String, i64)>, DbError>>;

/// Whether the device has a usable network.
type Network = LiveResults<coven::LiveQuery<Option<bool>, DbError>>;

/// What one download came to.
enum Fetch {
    Done(Result<Result<FetchedPerson, DownloadError>, coven::task::Bug>),
    /// The queue did not take whether MusicBrainz keeps the download waiting.
    Unrecorded(DbError),
    /// The library is closing.
    Closing,
    /// A person someone awaits comes first now.
    GiveWay,
}

/// Where a person being asked about stands, as what someone looks at changes.
struct Standing {
    /// Whether someone awaits them.
    awaited: bool,
    /// Whether a person someone awaits comes before them now.
    gives_way: bool,
}

/// Why a download could not ask about its person.
#[derive(Debug)]
enum DownloadError {
    Session(DownloadSessionError),
    Languages(DbError),
}

struct Worker {
    records: Records,
    sources: Arc<dyn DownloadSources>,
    /// Where a person's picture is fetched.
    images: Arc<dyn PictureImages>,
    diagnostics: Diagnostics,
    /// What the waits before another try pass on.
    clock: coven::ClockRef,
    looked_at: watch::Receiver<LookedAt>,
    /// The people whose pages open.
    opens: mpsc::UnboundedReceiver<String>,
    /// The people of opened pages whom the queue is still to be given, each
    /// with the backoff of a write that failed.
    unqueued: HashMap<String, Option<Retry>>,
    stop: CancellationToken,
    /// How many times in a row each person's download has failed, by the id
    /// they show as, which sets how long they wait.
    failures: HashMap<String, u32>,
    /// How many reads and writes of the queue have failed since one turn last
    /// went through, which sets how long the worker waits after the next.
    stalls: u32,
    /// Whether the device may have a usable network: false while coven says
    /// it has none.
    online: bool,
}

impl Worker {
    async fn run(mut self) {
        let store = self.records.store.clone();
        let mut queue = store.results(self.records.follow_download_queue());
        let mut network = store.results(bae_store::network::subscribe_network_usable(&store));
        // The network's state comes before the first download, which would
        // otherwise fail on a device that has none.
        let first = tokio::select! {
            () = self.stop.cancelled() => return,
            first = network.next() => first,
        };
        let Some(first) = first else { return };
        self.hear_network(first);
        while !self.stop.is_cancelled() {
            // One reading of the clock says which opened pages are queued in
            // this turn and how long the turn waits, so a wait that ends during
            // it wakes it.
            let now = self.clock.elapsed();
            let (pages, releases) = self.look(now).await;
            let retry = match self.end_due_retries().await {
                Ok(retry) => retry,
                Err(error) => {
                    self.diagnostics.report_failure("end the waits that have passed", &error);
                    if !self.stall().await {
                        return;
                    }
                    continue;
                }
            };
            if !self.online {
                if !self.wait(&mut queue, &mut network, retry, now).await {
                    return;
                }
                continue;
            }
            match self.records.next_download(&pages, &releases).await {
                Ok(Some((download, turn))) => {
                    let awaited = turn != Turn::Queue;
                    match self.download(download, awaited, &mut queue, &mut network).await {
                        Ok(()) => self.stalls = 0,
                        Err(error) => {
                            self.diagnostics
                                .report_failure("move a person to the queue's end", &error);
                            if !self.stall().await {
                                return;
                            }
                        }
                    }
                }
                Ok(None) => {
                    self.stalls = 0;
                    if !self.wait(&mut queue, &mut network, retry, now).await {
                        return;
                    }
                }
                Err(error) => {
                    self.diagnostics.report_failure("read the people to download", &error);
                    if !self.stall().await {
                        return;
                    }
                }
            }
        }
    }

    /// The people whose pages are open, the page opened last first, and the
    /// releases looked at, once the people whose pages opened are queued and
    /// wait out no backoff. A person the queue could not be given at `now` is
    /// given to it after a wait, or at once when their page opens again.
    async fn look(&mut self, now: Duration) -> (Vec<String>, Vec<String>) {
        // Seen first, so that a page opened after this wakes the worker again.
        let looked = {
            let looked_at = self.looked_at.borrow_and_update();
            (looked_at.pages(), looked_at.releases())
        };
        while let Ok(person_id) = self.opens.try_recv() {
            self.unqueued.insert(person_id, None);
        }
        let due: Vec<String> = self
            .unqueued
            .iter()
            .filter(|(_, retry)| retry.as_ref().is_none_or(|retry| retry.due <= now))
            .map(|(person_id, _)| person_id.clone())
            .collect();
        for person_id in due {
            match self.records.queue_opened_person(&person_id).await {
                Ok(shown) => {
                    self.unqueued.remove(&person_id);
                    match shown {
                        Some(shown) => {
                            self.failures.remove(&shown);
                        }
                        None => tracing::warn!(
                            "skipping the download for the open page of {person_id}, whom the \
                             library does not hold"
                        ),
                    }
                }
                Err(error) => {
                    self.diagnostics.report_failure("queue the person of an open page", &error);
                    let failed = self.unqueued.get(&person_id).and_then(Option::as_ref);
                    let retry = self.retry_after(failed);
                    self.unqueued.insert(person_id, Some(retry));
                }
            }
        }
        looked
    }

    /// The backoff after one more failure than `failed` counts.
    fn retry_after(&self, failed: Option<&Retry>) -> Retry {
        let failures = failed.map_or(0, |retry| retry.failures) + 1;
        Retry { failures, due: self.clock.elapsed() + RETRY.drawn_wait(failures) }
    }

    /// Make the people whose backoff has passed people to ask about now, and
    /// return when the soonest backoff left ends.
    async fn end_due_retries(&mut self) -> Result<Option<i64>, DbError> {
        let soonest = self.records.soonest_retry().await?;
        let now = epoch_ms(self.clock.now());
        if soonest.is_none_or(|at| at > now) {
            return Ok(soonest);
        }
        self.records.end_due_retries(now).await?;
        self.records.soonest_retry().await
    }

    /// Wait on the clock before the next turn, after a read or a write of the
    /// queue failed: the queue can't then say who waits or until when, so the
    /// worker waits itself, longer after each failure. False once the library
    /// is closing.
    async fn stall(&mut self) -> bool {
        self.stalls += 1;
        let waited = self.clock.deadline(RETRY.drawn_wait(self.stalls));
        tokio::select! {
            () = self.stop.cancelled() => false,
            () = waited => true,
        }
    }

    /// Note what `network` says of the device's network; a failed read leaves
    /// what was known.
    fn hear_network(&mut self, network: Result<Option<bool>, DbError>) {
        match network {
            Ok(usable) => self.online = usable != Some(false),
            Err(error) => self.diagnostics.report_failure("read the network's state", &error),
        }
    }

    /// Wait until the queue, the network, what someone looks at, the backoff
    /// that ends at `retry` or a wait for an opened page that runs past `now`
    /// may give the worker someone to download. False once the worker has
    /// nothing more to wait for.
    async fn wait(
        &mut self,
        queue: &mut Queue,
        network: &mut Network,
        retry: Option<i64>,
        now: Duration,
    ) -> bool {
        let retried = retry.map(|at| {
            let left = at.saturating_sub(epoch_ms(self.clock.now()));
            Duration::from_millis(u64::try_from(left).unwrap_or(0))
        });
        let queued_again = self
            .unqueued
            .values()
            .flatten()
            .map(|retry| retry.due)
            .filter(|due| *due > now)
            .min()
            .map(|due| due.saturating_sub(self.clock.elapsed()));
        let backoff =
            retried.into_iter().chain(queued_again).min().map(|left| self.clock.deadline(left));
        let backed_off = async {
            match backoff {
                Some(backoff) => backoff.await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            () = self.stop.cancelled() => false,
            event = queue.next() => event.is_some(),
            usable = network.next() => match usable {
                Some(usable) => {
                    self.hear_network(usable);
                    true
                }
                None => false,
            },
            changed = self.looked_at.changed() => changed.is_ok(),
            () = backed_off => true,
        }
    }

    /// Ask about `download`'s person and store what their sources give. An
    /// error is the queue not taking the wait that holds a failed download
    /// back.
    async fn download(
        &mut self,
        download: QueuedDownload,
        awaited: bool,
        queue: &mut Queue,
        network: &mut Network,
    ) -> Result<(), DbError> {
        let work = self.sources.new_work();
        self.await_work(awaited.then_some(work));
        let fetch = self.fetch(&download, work, awaited, queue, network).await;
        self.await_work(None);
        let failures = self.failures.get(&download.person_id).map_or(1, |failed| failed + 1);
        // When the person is asked about again, should this download have
        // failed.
        let retry_at = epoch_ms(self.clock.now() + RETRY.drawn_wait(failures));
        let (failed, written) = match fetch {
            Fetch::Closing | Fetch::GiveWay => return Ok(()),
            Fetch::Unrecorded(error) => {
                self.diagnostics.report_failure("record a wait for MusicBrainz", &error);
                (true, self.records.requeue_download(&download, retry_at).await)
            }
            Fetch::Done(Ok(Ok(fetched))) => {
                let retry = fetched.unanswered.then_some(retry_at);
                match self.records.store_download(&download, fetched, retry).await {
                    Ok(()) => (retry.is_some(), Ok(())),
                    Err(error) => {
                        self.diagnostics.report_failure("store a person's data", &error);
                        (true, self.records.requeue_download(&download, retry_at).await)
                    }
                }
            }
            Fetch::Done(Ok(Err(error))) => {
                match &error {
                    // A keychain the device can't read now: nothing of bae's
                    // is wrong, and the person waits.
                    DownloadError::Session(DownloadSessionError::Keyring(error)) => {
                        tracing::warn!("a person is asked about later: {error}")
                    }
                    DownloadError::Session(DownloadSessionError::Preferences(error))
                    | DownloadError::Languages(error) => {
                        self.diagnostics.report_failure("ask about a person", error)
                    }
                }
                (true, self.records.requeue_download(&download, retry_at).await)
            }
            Fetch::Done(Err(bug)) => {
                self.diagnostics.panicked(bug);
                (true, self.records.requeue_download(&download, retry_at).await)
            }
        };
        if failed {
            self.failures.insert(download.person_id, failures);
        } else {
            self.failures.remove(&download.person_id);
        }
        written
    }

    /// What the sources give `download`'s person, unless the library closes,
    /// or a person someone awaits comes before them. Records meanwhile whether
    /// MusicBrainz keeps the download waiting.
    async fn fetch(
        &mut self,
        download: &QueuedDownload,
        work: CallWork,
        mut awaited: bool,
        queue: &mut Queue,
        network: &mut Network,
    ) -> Fetch {
        let asking = ask(
            self.sources.clone(),
            self.images.clone(),
            self.diagnostics.clone(),
            download.clone(),
            CallClass::of_work(CallPriority::Background, work),
        );
        // Boxed: the future holds every source's ask.
        let asking = caught("a person's download", Box::pin(asking));
        tokio::pin!(asking);
        let sources = self.sources.clone();
        let mut busy = false;
        loop {
            tokio::select! {
                biased;
                () = self.stop.cancelled() => return Fetch::Closing,
                fetched = &mut asking => return Fetch::Done(fetched),
                () = sources.musicbrainz_held_up(work, !busy) => {
                    busy = !busy;
                    let said = self.records.set_musicbrainz_busy(&download.queued_id, busy).await;
                    if let Err(error) = said {
                        return Fetch::Unrecorded(error);
                    }
                    continue;
                }
                Some(usable) = network.next() => {
                    self.hear_network(usable);
                    continue;
                }
                Some(_) = queue.next() => {}
                Ok(()) = self.looked_at.changed() => {}
            }
            match self.standing(&download.person_id).await {
                Ok(standing) => {
                    awaited = standing.awaited;
                    if standing.gives_way {
                        if busy {
                            let queued = &download.queued_id;
                            if let Err(error) =
                                self.records.set_musicbrainz_busy(queued, false).await
                            {
                                return Fetch::Unrecorded(error);
                            }
                        }
                        return Fetch::GiveWay;
                    }
                }
                Err(error) => {
                    self.diagnostics.report_failure("read the people to download", &error);
                }
            }
            self.await_work(awaited.then_some(work));
        }
    }

    /// Where `person_id`, the person asked about, stands now.
    async fn standing(&mut self, person_id: &str) -> Result<Standing, DbError> {
        let now = self.clock.elapsed();
        let (pages, releases) = self.look(now).await;
        self.end_due_retries().await?;
        Ok(match self.records.next_download(&pages, &releases).await? {
            Some((next, turn)) if next.person_id == person_id => {
                Standing { awaited: turn != Turn::Queue, gives_way: false }
            }
            next => {
                let credited = self.records.credited_on(&releases, person_id).await?;
                let gives_way = match next {
                    // Their page opened later than any of this person's.
                    Some((_, Turn::Page)) => true,
                    Some((_, Turn::Release)) => !credited,
                    Some((_, Turn::Queue)) | None => false,
                };
                Standing { awaited: credited, gives_way }
            }
        })
    }

    /// Say which of the downloads' work a person awaits: `work`, or none.
    fn await_work(&self, work: Option<CallWork>) {
        let works: BTreeSet<CallWork> = work.into_iter().collect();
        self.sources.await_work(Awaiting::PersonDownloads, &works);
    }
}

/// `at` in milliseconds since the Unix epoch.
fn epoch_ms(at: SystemTime) -> i64 {
    time::UtcDateTime::from(at).unix_timestamp_millis()
}

/// What the sources give `download`'s person, each call admitted as `class`.
async fn ask(
    sources: Arc<dyn DownloadSources>,
    images: Arc<dyn PictureImages>,
    diagnostics: Diagnostics,
    download: QueuedDownload,
    class: CallClass,
) -> Result<FetchedPerson, DownloadError> {
    let session = sources.session().await.map_err(DownloadError::Session)?;
    let languages = sources.languages().await.map_err(DownloadError::Languages)?;
    let fetcher = PersonFetcher::new(session, images, diagnostics, languages, class);
    Ok(fetcher.fetch(&download.records, download.picture).await)
}

#[cfg(test)]
#[path = "person_downloads_tests.rs"]
pub(super) mod tests;
