//! Reading the queued lists of catalog artists (§2.3, "A person's page"), from
//! the library's opening to its closing: one call at a time, the lists of the
//! people whose pages are open first, the page opened last before the others,
//! and each call's answer stored before the next is made. So a list of
//! thousands of works holds no other list back for longer than one call.
//!
//! Each list is read at the server picked for its catalog. One that another
//! server answered so far starts again from its beginning.
//!
//! The calls go in the Background line, and in the Awaited line while a page
//! that shows the list is open (§3.4). A call that failed waits out a backoff
//! that doubles each time, and one that asking again cannot change waits until
//! the page is opened again. Nothing is asked while the device has no usable
//! network. It runs beside the downloads of people's data, so a list's pages
//! hold no person's picture and bio back.

use super::artist_lists::{ListFailure, ListProgress, ListStep, RoleTargets};
use super::person_downloads::{DownloadSessionError, DownloadSources, LookedAt, RETRY};
use super::Records;
use bae_catalogs::artist_lists::{ArtistList, ListRead, ListedItem, ROLE_BATCH};
use bae_catalogs::person_sources::{failure_of, SourceFailure};
use bae_catalogs::providers::Awaiting;
use bae_catalogs::rate_limiter::{CallClass, CallPriority, CallWork};
use bae_catalogs::servers::CatalogServer;
use bae_catalogs::CatalogError;
use bae_diagnostics::Diagnostics;
use bae_store::live_results::LiveResults;
use bae_store::DbError;
use bae_util::task_failure::caught;
use bae_util::timestamp::StoredTimestamp as _;
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;

/// The lists on the queue, followed to learn of one to read.
type Queue = LiveResults<coven::LiveQuery<Vec<super::artist_lists::QueuedList>, DbError>>;

/// The newest person queued to download, followed because a record that a
/// person gains queues their data, and their lists with it where their page is
/// open.
type People = LiveResults<coven::LiveQuery<Option<(String, i64)>, DbError>>;

/// Whether the device has a usable network.
type Network = LiveResults<coven::LiveQuery<Option<bool>, DbError>>;

/// The call that a list's progress asks for next.
enum NextCall {
    /// Read the list from the position `from`.
    Read { from: u32 },
    /// Resolve roles of a list that the catalog has answered whole.
    Resolve(RoleTargets),
}

/// What one call of a list came to.
enum Answer {
    /// A page of the list, as the server picked answered it.
    Read(CatalogServer, ListRead),
    /// The list was read so far at another server than the one now picked.
    Moved,
    Resolved(RoleTargets, Vec<ListedItem>),
    Failed(CallError),
    /// No role waited to be resolved.
    Nothing,
    /// The library is closing.
    Closing,
    /// A list of a page opened meanwhile comes first now.
    GiveWay,
    /// The queue could not be read.
    Unread(DbError),
}

/// Why a call of a list failed.
enum CallError {
    Session(DownloadSessionError),
    Catalog(CatalogError),
    /// The mirror picked has no such artist.
    NoRecord,
    Bug(coven::task::Bug),
}

pub(super) struct ListWorker {
    records: Records,
    sources: Arc<dyn DownloadSources>,
    diagnostics: Diagnostics,
    /// What the waits before another try pass on.
    clock: coven::ClockRef,
    looked_at: watch::Receiver<LookedAt>,
    stop: CancellationToken,
    /// The key of the newest page whose lists are queued.
    seen_page: u64,
    /// How many times in a row each list's call has failed.
    failures: HashMap<(ArtistList, String), u32>,
    /// How many reads and writes of the queue have failed since one turn last
    /// went through.
    stalls: u32,
    /// Whether the device may have a usable network.
    online: bool,
}

impl ListWorker {
    /// A worker that asks through `sources` for the lists `records` queues,
    /// until `stop` is cancelled.
    pub(super) fn new(
        records: Records,
        sources: Arc<dyn DownloadSources>,
        diagnostics: Diagnostics,
        clock: coven::ClockRef,
        looked_at: watch::Receiver<LookedAt>,
        stop: CancellationToken,
    ) -> Self {
        Self {
            records,
            sources,
            diagnostics,
            clock,
            looked_at,
            stop,
            seen_page: 0,
            failures: HashMap::new(),
            stalls: 0,
            online: true,
        }
    }

    pub(super) async fn run(mut self) {
        let store = self.records.store.clone();
        let mut queue = store.results(self.records.follow_list_queue());
        let mut people = store.results(self.records.follow_download_queue());
        let mut network = store.results(bae_store::network::subscribe_network_usable(&store));
        let first = tokio::select! {
            () = self.stop.cancelled() => return,
            first = network.next() => first,
        };
        let Some(first) = first else { return };
        self.hear_network(first);
        while !self.stop.is_cancelled() {
            let now = self.now_ms();
            let pages = match self.queue_open_pages().await {
                Ok(pages) => pages,
                Err(error) => {
                    self.diagnostics.report_failure("queue the lists of an open page", &error);
                    if !self.stall().await {
                        return;
                    }
                    continue;
                }
            };
            let next = match self.online {
                true => self.records.next_list_step(&pages, now).await,
                false => Ok(None),
            };
            match next {
                Ok(Some((step, awaited))) => {
                    match self.read_step(step, awaited, &mut network).await {
                        Ok(()) => self.stalls = 0,
                        Err(error) => {
                            self.diagnostics.report_failure("store a page of a list", &error);
                            if !self.stall().await {
                                return;
                            }
                        }
                    }
                }
                Ok(None) => {
                    self.stalls = 0;
                    if !self.wait(&mut queue, &mut people, &mut network, now).await {
                        return;
                    }
                }
                Err(error) => {
                    self.diagnostics.report_failure("read the lists to read", &error);
                    if !self.stall().await {
                        return;
                    }
                }
            }
        }
    }

    fn now_ms(&self) -> i64 {
        time::UtcDateTime::from(self.clock.now()).unix_timestamp_millis()
    }

    /// The people whose pages are open, the page opened last first, once the
    /// lists of each are queued. A page opened since the last turn has its
    /// queued lists read on at once.
    async fn queue_open_pages(&mut self) -> Result<Vec<String>, DbError> {
        let pages: Vec<(u64, String)> = self
            .looked_at
            .borrow_and_update()
            .pages
            .iter()
            .map(|(key, person_id)| (*key, person_id.clone()))
            .collect();
        for (key, person_id) in &pages {
            let opened = *key > self.seen_page;
            self.records.queue_artist_lists(person_id, opened).await?;
            self.seen_page = self.seen_page.max(*key);
        }
        Ok(pages.into_iter().rev().map(|(_, person_id)| person_id).collect())
    }

    /// Make the next call of `step`'s list and store what it answers. An error
    /// is the queue not taking it.
    async fn read_step(
        &mut self,
        step: ListStep,
        awaited: bool,
        network: &mut Network,
    ) -> Result<(), DbError> {
        let work = self.sources.new_work();
        self.await_work(awaited.then_some(work));
        let answer = self.ask(&step, work, network).await;
        self.await_work(None);
        let key = (step.list, step.artist_key.clone());
        let (written, failed) = match answer {
            Answer::Closing | Answer::GiveWay => return Ok(()),
            Answer::Unread(error) => return Err(error),
            Answer::Nothing => (self.records.finish_list(&step).await, None),
            Answer::Read(server, read) => {
                (self.records.store_list_read(&step, server, read).await, None)
            }
            Answer::Moved => (self.records.restart_list(&step).await, None),
            Answer::Resolved(targets, items) => {
                (self.records.store_resolved_roles(&step, targets, items).await, None)
            }
            Answer::Failed(error) => (Ok(()), Some(error)),
        };
        match (written, failed) {
            (Ok(()), None) => {
                self.failures.remove(&key);
                Ok(())
            }
            (Ok(()), Some(error)) => self.hold(&step, error).await,
            (Err(error), _) => Err(error),
        }
    }

    /// Hold `step`'s list back after its call failed.
    async fn hold(&mut self, step: &ListStep, error: CallError) -> Result<(), DbError> {
        let (failure, may_pass) = match error {
            CallError::Catalog(CatalogError::DiscogsNotConfigured) => {
                (ListFailure::NeedsKey, false)
            }
            CallError::NoRecord => {
                tracing::debug!(
                    "the mirror has no artist {} for the list {}",
                    step.artist_key,
                    step.list.key()
                );
                (ListFailure::NoRecord, false)
            }
            CallError::Catalog(error) => {
                tracing::warn!("a catalog's list could not be read: {error}");
                match failure_of(error) {
                    SourceFailure::MayPass => (ListFailure::Unreachable, true),
                    SourceFailure::Lasting => (ListFailure::Unreachable, false),
                    SourceFailure::KeyRefused => (ListFailure::NeedsKey, false),
                }
            }
            CallError::Session(DownloadSessionError::Keyring(error)) => {
                tracing::warn!("a catalog's list is read later: {error}");
                (ListFailure::Unreachable, true)
            }
            CallError::Session(DownloadSessionError::Preferences(error)) => {
                self.diagnostics.report_failure("read a catalog's list", &error);
                (ListFailure::Unreachable, true)
            }
            CallError::Bug(bug) => {
                self.diagnostics.panicked(bug);
                (ListFailure::Unreachable, true)
            }
        };
        let next_at = may_pass.then(|| {
            let failures = self.failures.entry((step.list, step.artist_key.clone())).or_insert(0);
            *failures += 1;
            time::UtcDateTime::from(self.clock.now() + RETRY.drawn_wait(*failures))
                .unix_timestamp_millis()
        });
        self.records.hold_list(step, next_at, failure).await
    }

    /// The next call of `step`'s list, unless the library closes or a list of
    /// a page opened meanwhile comes first.
    async fn ask(&mut self, step: &ListStep, work: CallWork, network: &mut Network) -> Answer {
        let call = match step.progress {
            ListProgress::Unread => NextCall::Read { from: 0 },
            ListProgress::ReadTo { from, .. } => NextCall::Read { from },
            ListProgress::Listed { .. } => {
                match self.records.unresolved_roles(step, ROLE_BATCH).await {
                    Ok(Some(targets)) => NextCall::Resolve(targets),
                    Ok(None) => return Answer::Nothing,
                    Err(error) => return Answer::Unread(error),
                }
            }
        };
        let class = CallClass::of_work(CallPriority::Background, work);
        let sources = self.sources.clone();
        let asked = step.clone();
        let asking = async move {
            let session = sources.session().await.map_err(CallError::Session)?;
            let server = session.people_server(asked.list.catalog());
            // The two servers order and count a list differently: going on at
            // this one from where the other stopped would leave entries unread,
            // which the end of the read then deletes.
            if asked.progress.server().is_some_and(|read_at| read_at != server) {
                return Ok(Answer::Moved);
            }
            match call {
                NextCall::Read { from } => {
                    match session.read_artist_list(asked.list, &asked.artist_key, from, class).await
                    {
                        Ok(read) => Ok(Answer::Read(server, read)),
                        // An artist that the catalog's own service lacks is an
                        // empty list, so only a mirror's absence comes here.
                        Err(error) if error.is_absent() => Err(CallError::NoRecord),
                        Err(error) => Err(CallError::Catalog(error)),
                    }
                }
                NextCall::Resolve(targets) => session
                    .resolve_roles(targets.kind, &targets.targets, class)
                    .await
                    .map(|items| Answer::Resolved(targets, items))
                    .map_err(CallError::Catalog),
            }
        };
        // Boxed: the future holds the whole call.
        let asking = caught("a catalog's list", Box::pin(asking));
        tokio::pin!(asking);
        loop {
            tokio::select! {
                biased;
                () = self.stop.cancelled() => return Answer::Closing,
                answered = &mut asking => {
                    return answered
                        .unwrap_or_else(|bug| Err(CallError::Bug(bug)))
                        .unwrap_or_else(Answer::Failed);
                }
                Some(usable) = network.next() => {
                    self.hear_network(usable);
                    continue;
                }
                Ok(()) = self.looked_at.changed() => {}
            }
            let pages = match self.queue_open_pages().await {
                Ok(pages) => pages,
                Err(error) => return Answer::Unread(error),
            };
            let next = match self.records.next_list_step(&pages, self.now_ms()).await {
                Ok(next) => next,
                Err(error) => return Answer::Unread(error),
            };
            let ours = next.as_ref().is_some_and(|(next, _)| {
                next.list == step.list && next.artist_key == step.artist_key
            });
            let awaited = match next {
                Some((_, true)) if !ours => return Answer::GiveWay,
                next => ours && next.is_some_and(|(_, awaited)| awaited),
            };
            self.await_work(awaited.then_some(work));
        }
    }

    /// Say which of the lists' work a person awaits: `work`, or none.
    fn await_work(&self, work: Option<CallWork>) {
        let works: BTreeSet<CallWork> = work.into_iter().collect();
        self.sources.await_work(Awaiting::ArtistLists, &works);
    }

    fn hear_network(&mut self, network: Result<Option<bool>, DbError>) {
        match network {
            Ok(usable) => self.online = usable != Some(false),
            Err(error) => self.diagnostics.report_failure("read the network's state", &error),
        }
    }

    /// Wait on the clock before the next turn, after a read or a write of the
    /// queue failed. False once the library is closing.
    async fn stall(&mut self) -> bool {
        self.stalls += 1;
        let waited = self.clock.deadline(RETRY.drawn_wait(self.stalls));
        tokio::select! {
            () = self.stop.cancelled() => false,
            () = waited => true,
        }
    }

    /// Wait until the queue, the network, what someone looks at, a person
    /// queued or the backoff that ends after `now` may give the worker a list
    /// to read. False once it has nothing more to wait for.
    async fn wait(
        &mut self,
        queue: &mut Queue,
        people: &mut People,
        network: &mut Network,
        now: i64,
    ) -> bool {
        let retry = match self.records.soonest_list_retry(now).await {
            Ok(retry) => retry,
            Err(error) => {
                self.diagnostics.report_failure("read the lists that wait", &error);
                return self.stall().await;
            }
        };
        let backoff = retry.map(|at| {
            let left = u64::try_from(at.saturating_sub(self.now_ms())).unwrap_or(0);
            self.clock.deadline(Duration::from_millis(left))
        });
        let backed_off = async {
            match backoff {
                Some(backoff) => backoff.await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            () = self.stop.cancelled() => false,
            event = queue.next() => event.is_some(),
            event = people.next() => event.is_some(),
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
}

#[cfg(test)]
#[path = "artist_list_downloads_tests.rs"]
mod tests;
