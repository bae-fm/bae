//! Stateful identify driver. Wraps identify's pure reducer with I/O, runtime, and
//! per-candidate cancellation. One `IdentifyService` per library; each
//! candidate runs in its own spawned driver task.

use crate::candidate_runtime::RunSubject;
use crate::extraction::{ExtractionWatch, SignalsSnapshot};
use crate::{CandidateRuntime, CandidateWork, IdentifyRunId, ImportEvent, ImportEventBus};
use bae_catalogs::rate_limiter::CallClass;
use bae_catalogs::servers::AskedServers;
use bae_catalogs::InternalFailure;
use bae_identify::signals::{ArtworkScan, SettledSignals, Signals};
use bae_identify::state::{step, Effect, IdentifyEvent, IdentifyState, TitleSearch};
use bae_identify::{LookupChoices, RunLookups};
use bae_store::DbError;
use bae_util::error_text::CauseChain;
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use tracing::{debug, warn};

mod effects;

use effects::dispatch_effect;

/// Forward an event back to the driver loop. Fire-and-forget: the driver owns the
/// only receiver and handles events serially. A closed channel means the driver
/// already exited (cancelled, or an effect raced past it), so the event is
/// dropped — warned, because it means a result went nowhere.
fn emit_step(tx: &mpsc::UnboundedSender<IdentifyEvent>, event: IdentifyEvent) {
    if let Err(err) = tx.send(event) {
        warn!("identify step channel closed; dropped {:?}", err.0);
    }
}

/// What an identify run says after a step it takes.
#[derive(Debug, Clone)]
pub enum RunReport {
    /// The run has no answer: it is still going, or it ended without one
    /// (`IdentifyState::Idle`).
    Unanswered(IdentifyState),
    /// The run's answer.
    Answered(RunAnswer),
}

/// A run's answer: its terminal state with the signals the run read, which
/// the write of the answer stores beside it. They are the newest the
/// extraction gave the run, shared by each reader of the event.
#[derive(Debug, Clone)]
pub enum RunAnswer {
    /// The run concluded about the folder: it found releases, found none, had
    /// nothing to look up, or a lookup failed. A run concludes only once the
    /// extraction settled.
    Concluded { state: IdentifyState, signals: Arc<SettledSignals> },
    /// bae's own failure ended the run (`IdentifyState::Error`), which may be
    /// before the extraction settled, and then it has no signals.
    Broke { state: IdentifyState, signals: Option<Arc<SettledSignals>> },
}

impl RunReport {
    #[cfg(test)]
    pub(crate) fn state(&self) -> &IdentifyState {
        match self {
            Self::Unanswered(state) => state,
            Self::Answered(answer) => answer.state(),
        }
    }

    /// What a run that stands at `state`, its extraction having last given it
    /// `signals`, says of itself.
    fn of(state: IdentifyState, signals: Option<Signals>) -> Self {
        let signals = || signals.and_then(SettledSignals::of).map(Arc::new);
        match state {
            IdentifyState::Idle | IdentifyState::Triangulating { .. } => Self::Unanswered(state),
            IdentifyState::Error { .. } => {
                Self::Answered(RunAnswer::Broke { signals: signals(), state })
            }
            IdentifyState::Found { .. }
            | IdentifyState::NotFoundAnywhere { .. }
            | IdentifyState::ManualOnly { .. }
            | IdentifyState::Failed { .. } => Self::Answered(RunAnswer::Concluded {
                signals: signals().expect("a run concludes only from settled signals"),
                state,
            }),
        }
    }
}

impl RunAnswer {
    pub fn state(&self) -> &IdentifyState {
        match self {
            Self::Concluded { state, .. } | Self::Broke { state, .. } => state,
        }
    }

    /// The state and the signals the write of the answer takes.
    pub fn into_parts(self) -> (IdentifyState, Option<Arc<SettledSignals>>) {
        match self {
            Self::Concluded { state, signals } => (state, Some(signals)),
            Self::Broke { state, signals } => (state, signals),
        }
    }
}

/// Thread-safe handle to the running identify service.
#[derive(Clone)]
pub struct IdentifyService {
    inner: Arc<IdentifyServiceInner>,
}

struct IdentifyServiceInner {
    /// Import's tables: what release groups were read to be.
    tables: crate::tables::ImportTables,
    /// The catalogs a run's lookups ask.
    catalogs: crate::CatalogSessions,
    /// Where a run reads the releases it ranks.
    release_reads: crate::ReleaseReads,
    /// The import service's set, which each run's driver and lookups run in:
    /// its close cancels every run and waits for what each is writing.
    tasks: bae_diagnostics::OwnedTasks,
    event_tx: ImportEventBus,
    /// What each run publishes is recorded here, and a folder candidate's
    /// run writes where it stands through it.
    candidates: CandidateRuntime,
    /// Source of [`IdentifyRunId`]s: every run this service starts is told
    /// apart from every other, including earlier runs of the same candidate.
    next_run: std::sync::atomic::AtomicU64,
    /// Where a run, a lookup or a write of what a run keeps that panics is
    /// reported.
    diagnostics: bae_diagnostics::Diagnostics,
    /// Every driver task, and every write of what a run keeps, for a test to
    /// wait until they have all returned.
    #[cfg(test)]
    driver_tasks: tokio_util::task::TaskTracker,
}

impl IdentifyServiceInner {
    /// End `run` of `key`, whose driver will say nothing more: let its work
    /// go, and say that it ended, so what waits on it stops waiting.
    fn end_run_without_driver(
        &self,
        work: CandidateWork,
        key: crate::CandidateKey,
        run: IdentifyRunId,
        generation: u64,
    ) {
        self.candidates.release_work(work, &key, generation).expect("candidate work lock poisoned");
        self.event_tx.send(ImportEvent::IdentifyStateChanged {
            candidate_key: key,
            run,
            report: RunReport::Unanswered(IdentifyState::Idle),
        });
    }
}

impl IdentifyService {
    /// Its runs are tasks of `tasks`. `candidates` is the runtime `event_tx`
    /// records into, which ends a
    /// removed or rebound candidate's run in the send that says so.
    pub fn new(
        tables: crate::tables::ImportTables,
        catalogs: crate::CatalogSessions,
        release_reads: crate::ReleaseReads,
        tasks: bae_diagnostics::OwnedTasks,
        event_tx: ImportEventBus,
        candidates: CandidateRuntime,
        diagnostics: bae_diagnostics::Diagnostics,
    ) -> IdentifyService {
        let inner = Arc::new(IdentifyServiceInner {
            tables,
            catalogs,
            release_reads,
            tasks,
            event_tx,
            candidates,
            next_run: std::sync::atomic::AtomicU64::new(1),
            diagnostics,
            #[cfg(test)]
            driver_tasks: tokio_util::task::TaskTracker::new(),
        });
        IdentifyService { inner }
    }

    /// Allocate the id for a run about to be started. Separate from starting
    /// it so a consumer can subscribe to the bus knowing which run it is
    /// waiting for before that run's first state is sent.
    pub fn new_run(&self) -> IdentifyRunId {
        IdentifyRunId::of_number(
            self.inner.next_run.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        )
    }

    /// Start identifying `key` as `run`. Fire-and-forget; states come back as
    /// `ImportEvent::IdentifyStateChanged` carrying `run`.
    ///
    /// `subject` is what the run identifies. A folder candidate's run writes
    /// where it stands — started, answered, ended — to the standings table
    /// before it sends the state that says so; a library release's has no
    /// standing.
    ///
    /// `class` is the run's, not the call's: every provider lookup this run
    /// dispatches asks to be admitted in it, so a run a person asked for
    /// outranks one the automatic admission picked up, and one whose work a
    /// person awaits outranks both.
    ///
    /// `title_search` is what the candidate's draft says about the release,
    /// which the run asks every provider once its identifiers have named
    /// nothing. `None` where the draft states no title.
    ///
    /// `snapshots` is the watch the extraction feeding this run handed out
    /// at its start. It holds the extraction's latest snapshot, so the driver
    /// reads what was last said whenever it looks — nothing is queued and
    /// nothing is missed — and reads only its own extraction.
    /// A check's run ([`RunSubject::Check`]) asks no catalog what the first
    /// answer's run asked, and searches by the words that run searched by in
    /// place of `title_search` — where it asks of the same servers by the same
    /// choices. Otherwise it is a run from the start.
    ///
    /// A run with no source to ask does not start, and this reports that it
    /// did not. Every source is switched off or missing its credential, so
    /// there is nothing to dispatch — and a run that dispatched nothing would
    /// settle as "found nothing anywhere", storing a verdict about a lookup
    /// that never happened. The candidate is left as it was; what to do about
    /// it is a settings question, and the surface reads the availability list
    /// to say so. Nothing will report on `run`, so a caller waiting on it
    /// stops waiting. Fails, starting nothing, when the servers can't be read.
    pub(crate) async fn start(
        &self,
        run: IdentifyRunId,
        key: crate::CandidateKey,
        subject: RunSubject,
        class: CallClass,
        choices: LookupChoices,
        title_search: Option<TitleSearch>,
        snapshots: ExtractionWatch,
    ) -> Result<bool, bae_store::DbError> {
        // The servers are taken once, here: a key added or a catalog switched
        // on since joins the next run rather than this one.
        // Read before the prior run is cancelled, so nothing comes between
        // the cancel and the start.
        let servers = self.inner.catalogs.asked_now().await?;
        // A restart (the user re-selects after a scan refresh, or changes what
        // the run asks about) supersedes the prior run — a candidate is
        // identified once at a time, and a run of it replaces the check of its
        // stored answer.
        let work = work_of(&subject);
        if work == CandidateWork::Identify {
            self.cancel(&key);
        }
        self.cancel_check(&key);

        if servers.catalogs().is_empty() {
            debug!("identify: {key} has no source to ask; not starting a run");
            return Ok(false);
        }

        let asked = match &subject {
            RunSubject::Check(asked) => {
                asked.asked_the_same(servers, &choices).then(|| asked.clone())
            }
            RunSubject::Candidate(_) | RunSubject::Release => None,
        };
        let title_search = match &asked {
            Some(asked) => asked.title_search(),
            None => title_search,
        };
        let inner = self.inner.clone();
        let panicked = self.inner.clone();
        let panicked_key = key.clone();
        let refused_key = key.clone();
        self.inner.candidates.start_work(
            work,
            key.clone(),
            self.inner.tasks.stop_token(),
            |token, generation| {
                let driver = async move {
                    run_driver(
                        inner,
                        run,
                        key,
                        subject,
                        generation,
                        class,
                        servers,
                        asked,
                        choices,
                        title_search,
                        token,
                        snapshots,
                    )
                    .await;
                };
                #[cfg(test)]
                let driver = self.inner.driver_tasks.track_future(driver);
                // A driver ends a step that panics as broken (see
                // `run_driver`); one that panics past that ends here.
                let started =
                    self.inner.tasks.spawn_to_end("identify a candidate", driver, move |_| {
                        panicked.end_run_without_driver(work, panicked_key, run, generation)
                    });
                // The service has stopped, so the run ends as a cancelled one
                // does.
                if let Err(closed) = started {
                    debug!("identify: {closed}");
                    self.inner.end_run_without_driver(work, refused_key, run, generation);
                }
            },
        );
        Ok(true)
    }

    /// Whether a run is in flight for `key`. A run that reached its verdict
    /// and one that was cancelled are both gone: the driver deregisters
    /// itself the moment it stops working.
    ///
    /// Nothing in the app asks: the identification queue is the only thing
    /// that starts a candidate's run, and its own entry says what that run is
    /// doing. A test asks to check that from the outside.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn is_running(&self, key: &crate::CandidateKey) -> bool {
        self.inner.candidates.is_working(CandidateWork::Identify, key)
    }

    /// Every key with a run in flight right now. What a change to the inputs
    /// every run reads — the library's provider list — has to act on: those
    /// runs answer the list as it was, and nothing else does.
    pub fn running_keys(&self) -> Vec<crate::CandidateKey> {
        self.inner.candidates.working_keys(CandidateWork::Identify)
    }

    /// Cancel an in-flight identify. Drops the driver task on the next
    /// await point.
    pub fn cancel(&self, key: &crate::CandidateKey) {
        self.inner.candidates.cancel_work(CandidateWork::Identify, key);
    }

    /// [`Self::cancel`] for the run that checks `key`'s stored answer against
    /// its pictures.
    pub fn cancel_check(&self, key: &crate::CandidateKey) {
        self.inner.candidates.cancel_work(CandidateWork::PictureCheck, key);
    }
}

/// The kind of work a run of `subject` is for its key.
fn work_of(subject: &RunSubject) -> CandidateWork {
    match subject {
        RunSubject::Candidate(_) | RunSubject::Release => CandidateWork::Identify,
        RunSubject::Check(_) => CandidateWork::PictureCheck,
    }
}

/// The driver loop for one candidate. Each iteration takes the extraction's
/// next snapshot or a lookup's completion, feeds it to the pure reducer,
/// sends the new state, and spawns the effects the reducer asked for —
/// whose results come back as further events. Ends when the reducer stops
/// moving: on the run's terminal state, or on cancellation.
///
/// While MusicBrainz keeps one of the run's lookups waiting by turning
/// everyone away, the run's rows say so.
///
/// The snapshots come off the watch the extraction handed out, which holds
/// only the latest: the reducer turns each into lookups and a catalog filter,
/// and every snapshot is the whole of what was read so far, so the latest is
/// the only one it needs.
async fn run_driver(
    inner: Arc<IdentifyServiceInner>,
    run: IdentifyRunId,
    key: crate::CandidateKey,
    subject: RunSubject,
    // Whether this is still the key's current run, so a run a later start
    // superseded cannot deregister its successor.
    generation: u64,
    class: CallClass,
    // The servers as the run took them when it started.
    servers: AskedServers,
    // What the run this one checks asked and got, which answers those
    // questions again.
    asked: Option<Arc<RunLookups>>,
    choices: LookupChoices,
    title_search: Option<TitleSearch>,
    token: CancellationToken,
    mut snapshots: ExtractionWatch,
) {
    let (event_tx, mut event_rx) = mpsc::unbounded_channel::<IdentifyEvent>();
    // The work the run's lookups are part of, which tells its wait on
    // MusicBrainz from every other's.
    let (class, work) = class.in_work(|| inner.catalogs.new_work());
    let driver = Driver { inner, run, key, subject, class, servers, asked, event_tx, token };
    let mut standing = RunStanding::NotStarted;
    // The newest signals the extraction gave the run, which its answer carries.
    let mut signals: Option<Signals> = None;
    let mut waiting_on_musicbrainz = false;

    let mut state = IdentifyState::Idle;
    // The run's first step is its start, ahead of anything the extraction has
    // already said: a snapshot taken in `Idle` leaves the run there, which is
    // what a cancelled run looks like.
    let mut start = Some(IdentifyEvent::Started { servers, choices, title_search });
    // Whether the extraction is still going. Its sender goes with it, and
    // once that is gone its last snapshot has been read: there is nothing
    // further to wait on there, only the lookups it started.
    let mut extracting = true;

    loop {
        let event = match start.take() {
            Some(start) => start,
            None => tokio::select! {
                biased;
                _ = driver.token.cancelled() => IdentifyEvent::Cancelled,
                () = driver.inner.catalogs.musicbrainz_held_up(work, !waiting_on_musicbrainz) => {
                    waiting_on_musicbrainz = !waiting_on_musicbrainz;
                    match driver.record_musicbrainz_wait(waiting_on_musicbrainz).await {
                        Ok(()) => continue,
                        Err(failure) => IdentifyEvent::Broke { failure },
                    }
                }
                changed = snapshots.changed(), if extracting => match changed {
                    Ok(()) => match snapshots.snapshot() {
                        Some(SignalsSnapshot {
                            signals,
                            audio,
                            artwork,
                        }) => IdentifyEvent::SignalsUpdated {
                            signals,
                            audio,
                            artwork,
                        },
                        None => continue,
                    },
                    // An extraction that ends having said nothing found its
                    // files changed or gone, so this run is of nothing. So did
                    // one that ends while it reads pictures: the check of an
                    // answer whose folder went out of reach.
                    Err(_) if !read_to_the_end(snapshots.snapshot()) => {
                        extracting = false;
                        IdentifyEvent::Cancelled
                    }
                    Err(_) => {
                        extracting = false;
                        continue;
                    }
                },
                event = event_rx.recv() => match event {
                    Some(e) => e,
                    None => return,
                },
            },
        };

        // A step that panics ends the run as bae's own error, as a step that
        // breaks does: from the state before it.
        let before = state.clone();
        state = match bae_util::task_failure::caught(
            "take an identify step",
            driver.advance(state, event, &mut standing, &mut signals),
        )
        .await
        {
            Ok(state) => state,
            Err(failed) => {
                let failure = driver.inner.diagnostics.panicked(failed).into();
                let broke = IdentifyEvent::Broke { failure };
                driver.advance(before, broke, &mut standing, &mut signals).await
            }
        };

        // The run is over the moment the reducer stops moving: a terminal state
        // is its answer, `Idle` is its cancellation. The driver deregisters and
        // returns either way — a run reads its inputs once, at its start, so
        // anything a person asks for afterwards is a new run with inputs of its
        // own rather than a message to this one.
        if state.is_terminal() || matches!(state, IdentifyState::Idle) {
            driver
                .inner
                .candidates
                .release_work(work_of(&driver.subject), &driver.key, generation)
                .expect("candidate work lock poisoned");
            return;
        }
    }
}

/// Whether an extraction whose last snapshot is `last` read all it was to.
fn read_to_the_end(last: Option<SignalsSnapshot>) -> bool {
    last.is_some_and(|last| !matches!(last.artwork, ArtworkScan::Reading { .. }))
}

/// What one driver holds for its whole run.
struct Driver {
    inner: Arc<IdentifyServiceInner>,
    run: IdentifyRunId,
    key: crate::CandidateKey,
    subject: RunSubject,
    class: CallClass,
    /// The servers as the run took them when it started.
    servers: AskedServers,
    /// What the run this one checks asked and got.
    asked: Option<Arc<RunLookups>>,
    /// Where the effects' answers come back to the driver loop.
    event_tx: mpsc::UnboundedSender<IdentifyEvent>,
    token: CancellationToken,
}

/// Where a folder candidate's run stands in the standings table, as its own
/// driver knows it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum RunStanding {
    /// Nothing reported yet.
    NotStarted,
    /// The table holds this run.
    Held,
    /// The table holds another identification of the candidate, or none — the
    /// run was cancelled before it started, the candidate was admitted again,
    /// or a decision ended its wait — so what the run reports is no
    /// standing's.
    Unheld,
}

impl Driver {
    /// Feed `event` to the reducer, record the state it lands on and where
    /// it leaves the run standing, send the state, and dispatch the effects
    /// it asked for. A terminal state's effects go out as well: what a run
    /// keeps beyond itself is asked for in the step that ends it, and written
    /// before that state is published. `signals` are the newest the
    /// extraction gave the run, which a snapshot's `event` replaces and the
    /// run's answer takes.
    async fn advance(
        &self,
        state: IdentifyState,
        event: IdentifyEvent,
        standing: &mut RunStanding,
        signals: &mut Option<Signals>,
    ) -> IdentifyState {
        // A snapshot's signals are stored with the state the run reached
        // from them.
        let read_signals = matches!(event, IdentifyEvent::SignalsUpdated { .. });
        if let IdentifyEvent::SignalsUpdated { signals: read, .. } = &event {
            *signals = Some(read.clone());
        }
        let before = state.clone();
        let (mut state, mut effects) = step(state, event);
        // What the run read of albums is kept before its answer is published,
        // so a keep that fails ends the run as broken, not as a success.
        if let Err(failure) = self.keep_album_links(&mut effects).await {
            (state, effects) = step(before, IdentifyEvent::Broke { failure });
        }
        let published = signals.as_ref().filter(|_| read_signals);
        let starting = *standing == RunStanding::NotStarted;
        match self.record(&state, published, standing).await {
            Ok(()) => {
                // The answer of a run that starts from no wait is refused, so
                // the run is cancelled in this step and asks no source.
                if starting && *standing == RunStanding::Unheld {
                    (state, effects) = step(state, IdentifyEvent::Cancelled);
                }
            }
            // A run that cannot say where it stands breaks in the step that
            // found so.
            Err(failure) => {
                (state, effects) = step(state, IdentifyEvent::Broke { failure });
            }
        }

        // Every state `step` returns is sent, including one identical to the
        // last (a stale response the reducer's `for_barcode` guard dropped).
        let read = if state.is_terminal() { signals.take() } else { None };
        self.inner.event_tx.send(ImportEvent::IdentifyStateChanged {
            candidate_key: self.key.clone(),
            run: self.run,
            report: RunReport::of(state.clone(), read),
        });

        // A check that makes no title search asks again what went with the
        // first answer's.
        let asked = match &self.asked {
            Some(asked) if state.skips_title_search() => {
                Some(Arc::new(asked.without_title_search()))
            }
            asked => asked.clone(),
        };
        for effect in effects {
            dispatch_effect(
                self.inner.clone(),
                self.servers,
                effect,
                self.class,
                asked.clone(),
                self.event_tx.clone(),
                self.token.clone(),
            );
        }
        state
    }

    /// Write what `effects` ask to keep of the albums the run read, taking
    /// those effects out of them. Nothing waits on this write but the run,
    /// which a failed write breaks; the bug is reported as well.
    async fn keep_album_links(&self, effects: &mut Vec<Effect>) -> Result<(), InternalFailure> {
        let mut read = Vec::new();
        effects.retain_mut(|effect| match effect {
            Effect::KeepAlbumLinks { kept } => {
                read.append(kept);
                false
            }
            _ => true,
        });
        if read.is_empty() {
            return Ok(());
        }
        let what = "keep what a run read of albums";
        self.inner.tables.replace_group_album_links(read).await.map_err(|error| {
            self.inner.diagnostics.report_failure(what, &error);
            InternalFailure { detail: format!("{what}: {error}") }
        })
    }

    /// Store `state` as what the run published, with `signals` where the
    /// step read new ones, and, for a folder candidate, write where it leaves
    /// the run standing: the first state starts it, in the same write, its
    /// answer moves it to being written, and `Idle` ends it. A folder
    /// candidate's state is stored only while the table names the run, and
    /// goes in the write that moves the standing off it.
    ///
    /// Fails when the run cannot say where it stands: the write that starts
    /// it did not land. Every other failed write is reported here and changes
    /// nothing about the run.
    async fn record(
        &self,
        state: &IdentifyState,
        signals: Option<&Signals>,
        standing: &mut RunStanding,
    ) -> Result<(), InternalFailure> {
        let candidates = &self.inner.candidates;
        let (key, run) = (&self.key, self.run);
        let files = match &self.subject {
            RunSubject::Candidate(files) => files,
            RunSubject::Release => {
                // No caller waits on the driver to hear it: a bug.
                if let Err(error) =
                    self.inner.tables.publish_release_run(key, run, state, signals).await
                {
                    self.report_run_failure(
                        "Store what a release identification run published",
                        &error,
                    );
                }
                return Ok(());
            }
            RunSubject::Check(_) => {
                // No caller waits on the driver to hear it: a bug.
                if let Err(error) =
                    self.inner.tables.publish_check_run(key, run, state, signals).await
                {
                    self.report_run_failure(
                        "Store what a check against a folder's pictures published",
                        &error,
                    );
                }
                return Ok(());
            }
        };
        match (*standing, state) {
            (RunStanding::Unheld, _) | (RunStanding::NotStarted, IdentifyState::Idle) => {}
            (RunStanding::Held, IdentifyState::Idle) => {
                // No caller waits on the driver to hear it: a bug.
                if let Err(error) = candidates.run_ended(key, run).await {
                    self.report_run_failure(
                        "Record that a candidate identification run ended",
                        &error,
                    );
                }
            }
            (RunStanding::NotStarted, _) => {
                match candidates.run_started(key, files, run, state, &self.token).await {
                    Ok(true) => {
                        *standing = RunStanding::Held;
                        if state.is_terminal() {
                            self.record_answer(state, standing).await;
                        }
                    }
                    Ok(false) => {
                        debug!(
                        "identify: {key} is not waiting for run {run:?}, or the run is cancelled; \
                         it holds no standing"
                    );
                        *standing = RunStanding::Unheld;
                    }
                    // The run cannot say where it stands, so it breaks: its
                    // answer says why, and the bug is reported.
                    Err(error) => {
                        self.report_run_failure(
                            "Record that a candidate identification run started",
                            &error,
                        );
                        *standing = RunStanding::Unheld;
                        return Err(InternalFailure::logged(
                            &format!("recording that {key}'s run started"),
                            error,
                        ));
                    }
                }
            }
            (RunStanding::Held, _) => {
                match self.inner.tables.publish_candidate_run(key, run, state, signals).await {
                    Ok(true) => {}
                    Ok(false) => {
                        debug!(
                            "identify: {key}'s run {run:?} published after it lost its standing"
                        );
                        *standing = RunStanding::Unheld;
                        return Ok(());
                    }
                    // No caller waits on the driver to hear it: a bug. The
                    // table still names the run, so its answer, below, still
                    // moves it.
                    Err(error) => self.report_run_failure(
                        "Store what a candidate identification run published",
                        &error,
                    ),
                }
                if state.is_terminal() {
                    self.record_answer(state, standing).await;
                }
            }
        }
        Ok(())
    }

    /// Store whether MusicBrainz keeps the run waiting. A failed write breaks
    /// the run, whose screens would otherwise keep what the write was to
    /// change; the bug is reported as well.
    async fn record_musicbrainz_wait(&self, waiting: bool) -> Result<(), InternalFailure> {
        let what = "Record a run's wait on MusicBrainz";
        self.inner
            .tables
            .set_candidate_run_musicbrainz_wait(&self.key, self.run, waiting)
            .await
            .map_err(|error| {
                self.report_run_failure(what, &error);
                InternalFailure { detail: format!("{what}: {error}") }
            })
    }

    /// The run reached `answer`, which is now being written.
    async fn record_answer(&self, answer: &IdentifyState, standing: &mut RunStanding) {
        let candidates = &self.inner.candidates;
        let (key, run) = (&self.key, self.run);
        match candidates.run_answered(key, run, answer.picks_unattended()).await {
            Ok(true) => {}
            Ok(false) => {
                debug!("identify: {key}'s run {run:?} answered after it lost its standing");
                *standing = RunStanding::Unheld;
            }
            // The table still names the run as running, so what it published
            // stays beside it until the write of its answer ends it.
            // No caller waits on the driver to hear it: a bug.
            Err(error) => self
                .report_run_failure("Record that a candidate identification run answered", &error),
        }
    }

    fn report_run_failure(&self, operation: &'static str, error: &DbError) {
        let (key, run) = (&self.key, self.run);
        self.inner.diagnostics.report_failure_as(
            operation,
            error,
            &format_args!("{key}'s run {run:?}: {}", CauseChain(error)),
        );
    }
}

#[cfg(test)]
#[path = "identify_service_tests.rs"]
mod tests;
