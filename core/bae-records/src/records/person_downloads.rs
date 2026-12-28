//! Downloading the data of the queued people (§2.3, "A person's data"), from
//! the library's opening to its closing: one person at a time, in the queue's
//! order, except that a person whose page someone has open comes first, and
//! then the people credited on a release whose details someone looks at.
//! Opening a person's page queues them.
//!
//! The catalogs admit a download's calls behind every call a person waits for,
//! and ahead of the rest while someone awaits its person. A download that a
//! source kept something back from, or that failed, waits out a backoff that
//! doubles each time, on the clock it is given, while the others go on.
//! Opening the library asks again at once, as does opening the person's page.

use super::person_download_queue::{QueuedDownload, Turn};
use super::Records;
use bae_catalogs::person_fill::{FetchedPerson, PersonFetcher, PictureImages};
use bae_catalogs::providers::CatalogSession;
use bae_catalogs::rate_limiter::{CallClass, CallPriority, CallWork};
use bae_diagnostics::{CategorizedError, Diagnostics, OwnedTasks};
use bae_store::live_results::LiveResults;
use bae_store::DbError;
use bae_util::retry::RetryPolicy;
use bae_util::task_failure::caught;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, watch};
use tokio_util::sync::CancellationToken;

/// The waits before a person is asked about again: a minute after the first
/// failure, and twice as long after each one after it, up to an hour.
const RETRY: RetryPolicy =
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

    /// Say which of the downloads' work a person awaits now, so that the
    /// catalogs admit its calls ahead of the others'.
    fn await_work(&self, works: &BTreeSet<CallWork>);
}

/// What someone looks at now, each by the key of the guard that says so. The
/// keys grow in the order they are given out.
#[derive(Default)]
struct LookedAt {
    next_key: u64,
    releases: BTreeMap<u64, String>,
    /// The people whose pages are open.
    pages: BTreeMap<u64, String>,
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
    /// The worker, which closing the library ends and waits for.
    tasks: OwnedTasks,
}

impl PersonDownloads {
    /// Start downloading on `runtime`, until `closing` is cancelled or
    /// [`Self::close`] ends it. The downloads ask through `sources`, fetch
    /// pictures through `images` and wait on `clock` before another try.
    pub fn start(
        records: Records,
        sources: Arc<dyn DownloadSources>,
        images: Arc<dyn PictureImages>,
        diagnostics: Diagnostics,
        clock: coven::ClockRef,
        runtime: tokio::runtime::Handle,
        closing: CancellationToken,
    ) -> Self {
        let looked_at = watch::Sender::new(LookedAt::default());
        let (opened, opens) = mpsc::unbounded_channel();
        let tasks = OwnedTasks::new(diagnostics.clone(), runtime, closing);
        let worker = Worker {
            looked_at: looked_at.subscribe(),
            opens,
            unqueued: HashMap::new(),
            stop: tasks.stop_token(),
            retries: HashMap::new(),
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
        Self { looked_at, opened, tasks }
    }

    /// A guard for one view of a release's details, which names no release
    /// until [`ReleaseLookedAt::at`] does.
    pub fn looking_at_release(&self) -> ReleaseLookedAt {
        let mut key = 0;
        self.looked_at.send_if_modified(|looked_at| {
            key = looked_at.new_key();
            false
        });
        ReleaseLookedAt { looked_at: self.looked_at.clone(), key }
    }

    /// The page of the person `person_id` is open until the guard drops. They
    /// are queued where their data is to download, asked about at once even
    /// though an earlier ask failed, and downloaded before anyone else.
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

    /// End the worker without waiting for it.
    pub fn stop(&self) {
        self.tasks.stop();
    }

    /// End the worker and wait for it to be gone, with any write it is in.
    pub async fn close(&self) {
        self.tasks.close().await;
    }
}

/// The wait before a person is asked about again.
struct Retry {
    failures: u32,
    /// When the wait ends, by the clock's `elapsed`.
    due: Duration,
}

/// The newest entry of the queue, followed to learn of a person to download.
type Queue =
    LiveResults<coven::ReconfigurableLiveQuery<Vec<String>, Option<(String, i64)>, DbError>>;

/// What one download came to.
enum Fetch {
    Done(Result<Result<FetchedPerson, DownloadError>, coven::task::Bug>),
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
    /// Each person waiting out a backoff, by the id they show as.
    retries: HashMap<String, Retry>,
}

impl Worker {
    async fn run(mut self) {
        let store = self.records.store.clone();
        let query = self.records.follow_download_queue();
        let requests = query.requests();
        let mut queue = store.results(query);
        let mut followed = Vec::new();
        while !self.stop.is_cancelled() {
            // One reading of the clock says who waits in this turn and how
            // long the turn waits, so a backoff that ends during it wakes it.
            let now = self.clock.elapsed();
            let (pages, releases) = self.look(now).await;
            let waiting = self.waiting(now);
            if waiting != followed {
                if requests.set(waiting.clone()).is_err() {
                    return;
                }
                followed = waiting.clone();
            }
            match self.records.next_download(&pages, &releases, &waiting).await {
                Ok(Some((download, turn))) => {
                    self.download(download, turn != Turn::Queue, &mut queue).await;
                }
                Ok(None) => {
                    if !self.wait(&mut queue, now).await {
                        return;
                    }
                }
                Err(error) => {
                    self.diagnostics.report_failure("read the people to download", &error);
                    if !self.wait(&mut queue, now).await {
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
                            self.retries.remove(&shown);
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

    /// The people waiting out a backoff at `now`, by id.
    fn waiting(&self, now: Duration) -> Vec<String> {
        let mut waiting: Vec<String> = self
            .retries
            .iter()
            .filter(|(_, retry)| retry.due > now)
            .map(|(id, _)| id.clone())
            .collect();
        waiting.sort_unstable();
        waiting
    }

    /// Wait until the queue, what someone looks at or a backoff that runs
    /// past `now` may give the worker someone to download. False once the
    /// worker has nothing more to wait for.
    async fn wait(&mut self, queue: &mut Queue, now: Duration) -> bool {
        let due = self
            .retries
            .values()
            .chain(self.unqueued.values().flatten())
            .map(|retry| retry.due)
            .filter(|due| *due > now)
            .min();
        let backoff = due.map(|due| self.clock.deadline(due.saturating_sub(self.clock.elapsed())));
        let backed_off = async {
            match backoff {
                Some(backoff) => backoff.await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            () = self.stop.cancelled() => false,
            event = queue.next() => event.is_some(),
            changed = self.looked_at.changed() => changed.is_ok(),
            () = backed_off => true,
        }
    }

    /// Ask about `download`'s person and store what their sources give.
    async fn download(&mut self, download: QueuedDownload, awaited: bool, queue: &mut Queue) {
        let work = self.sources.new_work();
        self.await_work(awaited.then_some(work));
        let fetch = self.fetch(&download, work, awaited, queue).await;
        self.await_work(None);
        let fetched = match fetch {
            Fetch::Done(fetched) => fetched,
            Fetch::Closing | Fetch::GiveWay => return,
        };
        let failed = match fetched {
            Ok(Ok(fetched)) => {
                let unanswered = fetched.unanswered;
                match self.records.store_download(&download, fetched).await {
                    Ok(()) => unanswered,
                    Err(error) => {
                        self.diagnostics.report_failure("store a person's data", &error);
                        self.requeue(&download).await;
                        true
                    }
                }
            }
            Ok(Err(error)) => {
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
                self.requeue(&download).await;
                true
            }
            Err(bug) => {
                self.diagnostics.panicked(bug);
                self.requeue(&download).await;
                true
            }
        };
        if failed {
            let retry = self.retry_after(self.retries.get(&download.person_id));
            self.retries.insert(download.person_id, retry);
        } else {
            self.retries.remove(&download.person_id);
        }
    }

    /// What the sources give `download`'s person, unless the library closes,
    /// or a person someone awaits comes before them.
    async fn fetch(
        &mut self,
        download: &QueuedDownload,
        work: CallWork,
        mut awaited: bool,
        queue: &mut Queue,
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
        loop {
            tokio::select! {
                biased;
                () = self.stop.cancelled() => return Fetch::Closing,
                fetched = &mut asking => return Fetch::Done(fetched),
                Some(_) = queue.next() => {}
                Ok(()) = self.looked_at.changed() => {}
            }
            match self.standing(&download.person_id).await {
                Ok(standing) => {
                    awaited = standing.awaited;
                    if standing.gives_way {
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
        let waiting = self.waiting(now);
        Ok(match self.records.next_download(&pages, &releases, &waiting).await? {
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
        self.sources.await_work(&works);
    }

    async fn requeue(&self, download: &QueuedDownload) {
        if let Err(error) = self.records.requeue_download(download).await {
            self.diagnostics.report_failure("move a person to the queue's end", &error);
        }
    }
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
mod tests;
