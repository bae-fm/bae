//! The queue, and the one loop that owns it. Surfaces read what the queue
//! publishes into the candidate runtime.

use super::*;
use bae_catalogs::providers::Awaiting;
use bae_catalogs::sources::AskFrom;
use futures_util::StreamExt as _;
use std::collections::{BTreeSet, VecDeque};
use tokio::task::JoinSet;

mod checks;
mod finish;
mod reactions;
mod requests;

use bae_util::task_failure::TaskFailed;
use finish::finish;
use reactions::handle_events;
use requests::request;

/// One candidate on the queue, and which admission put it there.
struct QueuedCandidate {
    candidate: FolderCandidate,
    admission: Admission,
}

/// Every entry that shares one identity. One member runs, and its stored
/// answer covers them all.
struct Job {
    identity: CandidateFiles,
    /// What the catalogs know the calls of every run of this job by, so a
    /// person opening one of its members moves them all ahead.
    work: CallWork,
    /// At least one: a job is removed with its last member.
    members: Vec<QueuedCandidate>,
    state: JobState,
}

/// Where a job stands. `representative` is the member whose run answers for
/// the job.
enum JobState {
    Waiting,
    Running {
        representative: crate::CandidateKey,
        run: IdentifyRunId,
        /// Where the run's lookups start in each catalog's order: at the
        /// next source once the run is in its second pass.
        asks_from: AskFrom,
    },
    Settling {
        representative: crate::CandidateKey,
        run: IdentifyRunId,
        /// Tells the settle to give its answer up before it writes.
        abandon: CancellationToken,
    },
}

impl Job {
    /// A job is a request when any of its members is.
    fn admission(&self) -> Admission {
        if self.members.iter().any(|member| member.admission == Admission::Requested) {
            Admission::Requested
        } else {
            Admission::Automatic
        }
    }

    /// The class its runs' calls ask for: by its admission, or awaited
    /// while a person has one of its members open.
    fn class(&self) -> CallClass {
        let priority = match self.admission() {
            Admission::Requested => CallPriority::Requested,
            Admission::Automatic => CallPriority::Background,
        };
        CallClass::of_work(priority, self.work)
    }

    fn holds(&self, key: &crate::CandidateKey) -> bool {
        self.members.iter().any(|member| member.candidate.key() == *key)
    }

    fn keys(&self) -> Vec<crate::CandidateKey> {
        self.members.iter().map(|member| member.candidate.key()).collect()
    }

    /// Whether a run of this job holds one of the queue's slots, which a run
    /// holds in its first pass. A run in its second pass has read the
    /// folder's files and only asks sources, which may keep it waiting for a
    /// long time, so it holds none. A settling job holds none either: its run
    /// has answered, and reading the release the answer picks runs beside the
    /// queue rather than ahead of the next run.
    fn holds_a_slot(&self) -> bool {
        match self.state {
            JobState::Running { asks_from: AskFrom::First, .. } => true,
            JobState::Running { asks_from: AskFrom::Next, .. }
            | JobState::Waiting
            | JobState::Settling { .. } => false,
        }
    }

    /// Its running run reported that its lookups start `from` there.
    fn run_asks_from(&mut self, from: AskFrom) {
        let JobState::Running { asks_from, .. } = &mut self.state else {
            unreachable!("the job was found running");
        };
        *asks_from = from;
    }

    /// The member whose run is answering this job, while one is running.
    fn running_representative(&self) -> Option<crate::CandidateKey> {
        match &self.state {
            JobState::Running { representative, .. } => Some(representative.clone()),
            JobState::Waiting | JobState::Settling { .. } => None,
        }
    }

    /// Every member with the files it is identified as.
    fn marks(&self) -> Vec<(crate::CandidateKey, CandidateFiles)> {
        self.members
            .iter()
            .map(|member| (member.candidate.key(), CandidateFiles::of(&member.candidate)))
            .collect()
    }

    /// Mark every member as waiting again; a run's first report took its
    /// representative's mark off.
    async fn mark_waiting(&self, context: &Context) {
        record(
            context,
            "Mark a job's candidates waiting",
            None,
            context.import.admit_identification(self.marks(), self.admission()).await,
        );
    }

    /// Keep waiting the members whose marks still wait. A decision that the
    /// queue has not heard of yet may have ended one, which stays ended.
    async fn keep_waiting(&self, context: &Context) {
        record(
            context,
            "Keep a job's candidates waiting",
            None,
            context.import.requeue_identification(self.keys(), self.admission()).await,
        );
    }
}

/// How the queue holds one key.
struct Held {
    admission: Admission,
    identity: CandidateFiles,
    /// Whether a run of this key's own is answering or being written.
    running: bool,
}

/// Every identification that is waiting, running, or being written.
#[derive(Default)]
pub(super) struct Queue {
    /// The jobs in the order they run: requests first, each in the order it
    /// was admitted. A job a person has open runs ahead of them all.
    jobs: VecDeque<Job>,
    /// The candidate each open pane shows, once per pane showing it.
    shown: Vec<crate::CandidateKey>,
    /// The checks of stored answers against their folders' pictures, which
    /// take no slot.
    checks: checks::Checks,
}

impl Queue {
    /// Whether a person has one of `job`'s members open.
    fn is_awaited(&self, job: &Job) -> bool {
        job.members.iter().any(|member| self.shown.contains(&member.candidate.key()))
    }

    /// The work of every job and every check a person has open.
    fn awaited_work(&self) -> BTreeSet<CallWork> {
        self.jobs
            .iter()
            .filter(|job| self.is_awaited(job))
            .map(|job| job.work)
            .chain(self.checks.awaited_work(&self.shown))
            .collect()
    }

    /// A pane that showed `was` shows `now`.
    fn show(&mut self, was: Option<crate::CandidateKey>, now: Option<crate::CandidateKey>) {
        if let Some(was) = was {
            if let Some(at) = self.shown.iter().position(|shown| *shown == was) {
                self.shown.swap_remove(at);
            }
        }
        self.shown.extend(now);
    }

    fn index_of_key(&self, key: &crate::CandidateKey) -> Option<usize> {
        self.jobs.iter().position(|job| job.holds(key))
    }

    fn index_of_identity(&self, identity: &CandidateFiles) -> Option<usize> {
        self.jobs.iter().position(|job| &job.identity == identity)
    }

    /// How the queue holds `key`, if it does.
    fn held(&self, key: &crate::CandidateKey) -> Option<Held> {
        let job = &self.jobs[self.index_of_key(key)?];
        let member = job
            .members
            .iter()
            .find(|member| member.candidate.key() == *key)
            .expect("the located job holds the key");
        let running = match &job.state {
            JobState::Waiting => false,
            JobState::Running { representative, .. }
            | JobState::Settling { representative, .. } => representative == key,
        };
        Some(Held { admission: member.admission, identity: job.identity.clone(), running })
    }

    /// Whether no job `drain` names is left.
    #[cfg(any(test, feature = "test-utils"))]
    fn is_drained(&self, drain: super::Drain) -> bool {
        match drain {
            super::Drain::Automatic => {
                !self.jobs.iter().any(|job| job.admission() == Admission::Automatic)
            }
            super::Drain::Every => self.jobs.is_empty(),
        }
    }

    /// How many jobs hold a slot: the ones whose runs are in their first
    /// pass.
    fn held_slots(&self) -> usize {
        self.jobs.iter().filter(|job| job.holds_a_slot()).count()
    }

    /// Put every candidate on the queue under `admission` and mark them all in
    /// one change: the one way onto the queue.
    ///
    /// An automatic job goes to the back and a request goes ahead of every
    /// waiting automatic job. A candidate already held as this identity is
    /// left alone by an automatic admission and restarted by a request; one
    /// held as another identity is taken out first.
    pub(super) async fn place(
        &mut self,
        context: &Context,
        candidates: Vec<FolderCandidate>,
        admission: Admission,
    ) {
        let mut marked = Vec::new();
        for candidate in candidates {
            let key = candidate.key();
            let identity = CandidateFiles::of(&candidate);
            if let Some(index) = self.index_of_key(&key) {
                if admission == Admission::Automatic && self.jobs[index].identity == identity {
                    continue;
                }
                self.take_out(context, &key).await;
            }
            checks::replace(context, self, &key, &identity).await;
            let mark = (key, identity.clone());
            let entry = QueuedCandidate { candidate, admission };
            match (self.index_of_identity(&identity), admission) {
                (Some(index), Admission::Automatic) => self.jobs[index].members.push(entry),
                (Some(index), Admission::Requested) => {
                    let job = &mut self.jobs[index];
                    // The person's candidate is the one whose files the run reads.
                    job.members.insert(0, entry);
                    let running = job.running_representative();
                    job.state = JobState::Waiting;
                    if let Some(representative) = running {
                        cancel(context, &representative).await;
                    }
                    let job = self.jobs.remove(index).expect("the located job still exists");
                    job.mark_waiting(context).await;
                    let position = self.request_position();
                    self.jobs.insert(position, job);
                }
                (None, _) => {
                    let job = Job {
                        identity,
                        work: context.catalogs.new_work(),
                        members: vec![entry],
                        state: JobState::Waiting,
                    };
                    match admission {
                        Admission::Automatic => self.jobs.push_back(job),
                        Admission::Requested => {
                            let position = self.request_position();
                            self.jobs.insert(position, job);
                        }
                    }
                }
            }
            marked.push(mark);
        }
        record(
            context,
            "Mark the admitted candidates waiting",
            None,
            context.import.admit_identification(marked, admission).await,
        );
    }

    /// Remove `key` from whatever job holds it, ending the run it was
    /// answering for, and leave its mark to the caller.
    async fn take_out(&mut self, context: &Context, key: &crate::CandidateKey) {
        let Some(index) = self.index_of_key(key) else {
            return;
        };
        // A settling job keeps its answer: the write ends itself either way.
        let lost_its_run = matches!(
            &self.jobs[index].state,
            JobState::Running { representative, .. } if representative == key
        );
        if lost_its_run {
            cancel(context, key).await;
        }
        self.leave_job(context, index, key, lost_its_run).await;
    }

    /// A combine or a separation replaced the release at `key` while the
    /// answer of its run is settled: the queue gives the settle up, so the
    /// rest of its job does not wait for an answer the write refuses, and a
    /// release that comes back does not join a job that is over. A release
    /// gone for another reason keeps its settle, and so does one whose answer
    /// the write stored before the decision, which then refused nothing.
    async fn give_up_settle(&mut self, context: &Context, key: &crate::CandidateKey) {
        let settling = self.jobs.iter().enumerate().find_map(|(index, job)| match &job.state {
            JobState::Settling { representative, run, abandon } if representative == key => {
                Some((index, *run, abandon.clone()))
            }
            _ => None,
        });
        let Some((index, run, abandon)) = settling else {
            return;
        };
        match context.import.identification_answer_refused(run).await {
            Ok(true) => {}
            Ok(false) => return,
            Err(error) => {
                record(
                    context,
                    "Read whether an identification run's answer is refused",
                    Some(key),
                    Err(error),
                );
                return;
            }
        }
        abandon.cancel();
        self.leave_job(context, index, key, true).await;
    }

    /// Remove `key` from the job at `index`, if it is a member. `run_over`
    /// says that the job's run was `key`'s and will not answer for it, so the
    /// rest wait for a run of their own.
    async fn leave_job(
        &mut self,
        context: &Context,
        index: usize,
        key: &crate::CandidateKey,
        run_over: bool,
    ) {
        let job = &mut self.jobs[index];
        job.members.retain(|member| member.candidate.key() != *key);
        if run_over {
            job.state = JobState::Waiting;
        }
        if job.members.is_empty() {
            self.jobs.remove(index);
        } else if run_over {
            // The rest have waited for this answer, so they go to the head.
            let job = self.jobs.remove(index).expect("the located job still exists");
            job.keep_waiting(context).await;
            self.jobs.push_front(job);
        }
    }

    /// A person asked to import the files at `keys` once their pick's cover
    /// arrives, which ended each one's identification in its own write: their
    /// job leaves the queue whole, so that none of them is admitted again.
    async fn drop_asked(&mut self, context: &Context, keys: &[crate::CandidateKey]) {
        while let Some(index) = keys.iter().find_map(|key| self.index_of_key(key)) {
            let job = self.jobs.remove(index).expect("the located job exists");
            if let Some(representative) = job.running_representative() {
                cancel(context, &representative).await;
            }
        }
        for key in keys {
            checks::follow_check(context, self, key).await;
        }
    }

    /// Take `key` off the queue and off its waiting mark.
    async fn withdraw(&mut self, context: &Context, key: &crate::CandidateKey) {
        self.take_out(context, key).await;
        withdraw(context, key).await;
    }

    /// A person cancelled `key`'s identification: its whole job leaves the
    /// queue, its run ends and an answer being written is given up, and
    /// nothing else happens. A run the queue did not start, such as a library
    /// release's re-identify sheet, is ended too.
    ///
    /// Every ending is tried; the first that could not be written is the
    /// cancel's failure, for the person who asked.
    async fn cancel(
        &mut self,
        context: &Context,
        key: &crate::CandidateKey,
    ) -> Result<(), crate::ImportError> {
        let Some(index) = self.index_of_key(key) else {
            // A check is no identification, so a cancel leaves it going. Its
            // extraction runs under the key, which ending an identification
            // would stop.
            if self.checks.is_running(key) {
                return Ok(());
            }
            return context.import.cancel_identification(key).await;
        };
        let job = self.jobs.remove(index).expect("the located job still exists");
        self.end_cancelled(context, job).await
    }

    async fn end_cancelled(
        &mut self,
        context: &Context,
        job: Job,
    ) -> Result<(), crate::ImportError> {
        let mut ended = Ok(());
        match &job.state {
            JobState::Waiting => {}
            JobState::Running { representative, .. } => {
                first_failure(
                    &mut ended,
                    context.import.cancel_identification(representative).await,
                );
            }
            // The write of an answer may have begun, which then stores its
            // pick and no Import asked of it, the standing having ended.
            JobState::Settling { abandon, representative, .. } => {
                abandon.cancel();
                first_failure(
                    &mut ended,
                    context.import.cancel_identification(representative).await,
                );
            }
        }
        for key in job.keys() {
            first_failure(&mut ended, context.import.withdraw_identification(&key).await);
        }
        // A pick that the cancelled run or an earlier one stored imports
        // nothing by the fetch of its cover.
        first_failure(
            &mut ended,
            context
                .tables
                .hold_pick_cover_import(&job.identity.content_hash)
                .await
                .map_err(Into::into),
        );
        // A cancel ends the run, and the check an earlier answer is owed goes
        // on.
        for key in job.keys() {
            checks::join(context, self, &key).await;
        }
        info!("identification: cancelled {} candidate(s) of one job", job.members.len());
        ended
    }

    /// Take every entry with this identity off the queue because a read its
    /// run starts from failed, and record the failure as each one's
    /// identification, so its pane shows it and Retry identifies it again.
    async fn fail_start(
        &mut self,
        context: &Context,
        identity: &CandidateFiles,
        doing: &str,
        error: &crate::ImportError,
    ) {
        let Some(index) = self.index_of_identity(identity) else {
            return;
        };
        let job = self.jobs.remove(index).expect("the located job still exists");
        for (key, files) in job.marks() {
            record(
                context,
                "Record that an identification run could not start",
                Some(&key),
                context
                    .import
                    .fail_identification_start(
                        &key,
                        &files,
                        crate::SaveFailure::NotWritten {
                            error: format!("could not {doing}: {error}"),
                        },
                    )
                    .await,
            );
        }
        for key in job.keys() {
            checks::join(context, self, &key).await;
        }
    }

    /// The waiting job a person has open, else the one nearest the front,
    /// while a slot is free.
    fn next_waiting(&self) -> Option<usize> {
        if self.held_slots() >= MAX_IN_FLIGHT {
            return None;
        }
        let waiting = |job: &Job| matches!(job.state, JobState::Waiting);
        self.jobs
            .iter()
            .position(|job| waiting(job) && self.is_awaited(job))
            .or_else(|| self.jobs.iter().position(waiting))
    }

    /// Stop every run the queue has going, at shutdown.
    async fn cancel_every_run(&self, context: &Context) {
        for job in &self.jobs {
            if let JobState::Running { representative, .. } = &job.state {
                cancel(context, representative).await;
            }
        }
        checks::stop_all(context, self).await;
    }

    /// The running job whose representative is `key` on `run`; a superseded
    /// run matches none.
    fn running_job(&self, key: &crate::CandidateKey, run: IdentifyRunId) -> Option<usize> {
        self.jobs.iter().position(|job| {
            matches!(
                &job.state,
                JobState::Running { representative, run: running, .. }
                    if representative == key && *running == run
            )
        })
    }

    /// The settling job an answer belongs to, if the queue still has one.
    fn settling_job(
        &self,
        identity: &CandidateFiles,
        key: &crate::CandidateKey,
        run: IdentifyRunId,
    ) -> Option<usize> {
        self.jobs.iter().position(|job| {
            &job.identity == identity
                && matches!(
                    &job.state,
                    JobState::Settling { representative, run: settling, .. }
                        if representative == key && *settling == run
                )
        })
    }
}

/// What became of a standing write the queue made. The queue runs on its
/// own, so no caller waits on it to hear a failure: one is a bug, reported as
/// one, and the candidate reads as the table last held it.
pub(super) fn record(
    context: &Context,
    operation: &'static str,
    candidate: Option<&crate::CandidateKey>,
    written: Result<(), crate::ImportError>,
) {
    if let Err(error) = written {
        let cause = bae_util::error_text::CauseChain(&error);
        match candidate {
            Some(key) => context.diagnostics.report_failure_as(
                operation,
                &error,
                &format_args!("{key}: {cause}"),
            ),
            None => context.diagnostics.report_failure(operation, &error),
        }
    }
}

/// Keep the first failure of several writes tried in turn.
fn first_failure(kept: &mut Result<(), crate::ImportError>, next: Result<(), crate::ImportError>) {
    if kept.is_ok() {
        *kept = next;
    }
}

/// End `key`'s identification: its run stops, and its standing says so.
async fn cancel(context: &Context, key: &crate::CandidateKey) {
    record(
        context,
        "End a candidate's identification",
        Some(key),
        context.import.cancel_identification(key).await,
    );
}

/// Take `key` off its waiting mark.
pub(super) async fn withdraw(context: &Context, key: &crate::CandidateKey) {
    record(
        context,
        "Take a candidate off the identification queue",
        Some(key),
        context.import.withdraw_identification(key).await,
    );
}

/// Run the queue until the token is cancelled. A setting changing puts nothing
/// on the queue and takes nothing off it, so the preferences are only read.
pub(super) async fn run(
    context: &Context,
    token: &CancellationToken,
    bus: &mut crate::ImportEvents,
    commands: &mut mpsc::UnboundedReceiver<Command>,
    retried_covers: &mut mpsc::UnboundedReceiver<crate::pick_cover_fetches::RunningPickCover>,
) {
    let mut queue = Queue::default();
    // The work whose calls the catalogs admit as awaited. Nothing is awaited
    // as the queue starts, whatever a queue before it left awaited.
    let mut awaited = BTreeSet::new();
    context.catalogs.await_work(Awaiting::Identification, &awaited);
    #[cfg(any(test, feature = "test-utils"))]
    let mut waiting_for_drain: Vec<(super::Drain, tokio::sync::oneshot::Sender<()>)> = Vec::new();
    #[cfg(any(test, feature = "test-utils"))]
    let mut commands_taken: Vec<tokio::sync::oneshot::Sender<()>> = Vec::new();
    let mut settling = JoinSet::<(AnsweredRun, Settled)>::new();
    let mut checking = JoinSet::<(IdentifyRunId, CheckSettled)>::new();
    let mut fetching = JoinSet::<()>::new();
    // Shutdown cancels the settles and the covers' downloads and waits for
    // them rather than aborting a durable write.
    let settle_token = token.child_token();
    let fetch_token = token.child_token();
    // The covers a closed library left to fetch.
    match context.import.pick_covers_left_to_fetch().await {
        Ok(fetches) => {
            for fetch in fetches {
                fetch_cover(context, &fetch_token, &mut fetching, fetch);
            }
        }
        Err(error) => record(context, "Read the covers of picks left to fetch", None, Err(error)),
    }
    checks::join_owed(context, &mut queue).await;

    loop {
        let now_awaited = queue.awaited_work();
        if now_awaited != awaited {
            context.catalogs.await_work(Awaiting::Identification, &now_awaited);
            awaited = now_awaited;
        }
        fill_slots(context, &mut queue).await;
        checks::fill(context, &mut queue).await;
        #[cfg(any(test, feature = "test-utils"))]
        {
            for taken in std::mem::take(&mut commands_taken) {
                #[expect(
                    clippy::let_underscore_must_use,
                    reason = "a test that stopped waiting needs no answer"
                )]
                let _ = taken.send(());
            }
            let checks_idle = queue.checks.is_idle(context.import.picture_reader_awaited());
            let (done, waiting) =
                std::mem::take(&mut waiting_for_drain).into_iter().partition(|(drain, _)| {
                    queue.is_drained(*drain)
                        && checks_idle
                        && settling.is_empty()
                        && checking.is_empty()
                        && fetching.is_empty()
                });
            waiting_for_drain = waiting;
            for (_, drained) in done {
                #[expect(
                    clippy::let_underscore_must_use,
                    reason = "a test that stopped waiting needs no answer"
                )]
                let _ = drained.send(());
            }
        }

        tokio::select! {
            biased;
            _ = token.cancelled() => {
                info!("identification: the queue is shutting down");
                queue.cancel_every_run(context).await;
                while let Some(result) = settling.join_next().await {
                    if let Err(error) = result {
                        context.diagnostics.bug(TaskFailed::of_join(SETTLE_ANSWER, error));
                    }
                }
                while let Some(result) = checking.join_next().await {
                    if let Err(error) = result {
                        context.diagnostics.bug(TaskFailed::of_join(SETTLE_CHECK, error));
                    }
                }
                while let Some(result) = fetching.join_next().await {
                    if let Err(error) = result {
                        context.diagnostics.bug(TaskFailed::of_join(FETCH_COVER, error));
                    }
                }
                return;
            }
            // Heard before the commands: a test's wait for the queue to drain,
            // sent after a retry, then finds its fetch running.
            Some(fetch) = retried_covers.recv() => {
                fetch_cover(context, &fetch_token, &mut fetching, fetch);
            }
            Some(command) = commands.recv() => {
                // Every event sent before the command is on the bus by now, and
                // is heard first: a decision announced before a request must
                // not take off the queue the job the request puts on it.
                let events = pending(bus).collect();
                handle_events(
                    context,
                    &mut queue,
                    &settle_token,
                    &mut settling,
                    &mut checking,
                    events,
                )
                .await;
                match command {
                    Command::Request { candidate_key } => {
                        request(context, &mut queue, candidate_key).await;
                    }
                    Command::Shown { was, now } => queue.show(was, now),
                    Command::RestartChecks => checks::restart(context, &mut queue).await,
                    Command::Cancel { candidate_keys, done } => {
                        let mut cancelled = Ok(());
                        for key in &candidate_keys {
                            first_failure(&mut cancelled, queue.cancel(context, key).await);
                        }
                        if done.send(cancelled).is_err() {
                            debug!("identification: the cancel's caller left before it ended");
                        }
                    }
                    Command::CancelAll { done } => {
                        let keys: Vec<crate::CandidateKey> = queue.jobs.iter().flat_map(Job::keys).collect();
                        let mut cancelled = Ok(());
                        for key in &keys {
                            first_failure(&mut cancelled, queue.cancel(context, key).await);
                        }
                        if done.send(cancelled).is_err() {
                            debug!("identification: the cancel's caller left before it ended");
                        }
                    }
                    #[cfg(any(test, feature = "test-utils"))]
                    Command::AwaitDrained { drain, drained } => {
                        waiting_for_drain.push((drain, drained));
                    }
                    #[cfg(any(test, feature = "test-utils"))]
                    Command::AwaitCommandsTaken { taken } => {
                        // Answered after the next fill, once the command's
                        // jobs have the slots they can have.
                        commands_taken.push(taken);
                    }
                }
            }
            // A settle catches its own panic, so only its runtime ending can
            // fail its join.
            Some(result) = settling.join_next() => match result {
                Ok((answered, settled)) => {
                    finish(context, &mut queue, &fetch_token, &mut fetching, answered, settled).await;
                }
                Err(error) => {
                    context.diagnostics.bug(TaskFailed::of_join(SETTLE_ANSWER, error));
                }
            },
            Some(result) = checking.join_next() => match result {
                Ok((run, settled)) => {
                    checks::finish(context, &mut queue, &fetch_token, &mut fetching, run, settled)
                        .await;
                }
                Err(error) => {
                    context.diagnostics.bug(TaskFailed::of_join(SETTLE_CHECK, error));
                }
            },
            // A check's pictures are with the reader: the next one may start,
            // as the loop fills the queue again.
            Some(()) = queue.checks.next_handed_out() => {}
            // A fetch catches the panics of its download and of its write, so
            // its join fails when its runtime ends.
            Some(result) = fetching.join_next() => {
                if let Err(error) = result {
                    context.diagnostics.bug(TaskFailed::of_join(FETCH_COVER, error));
                }
            }
            event = bus.recv() => {
                let Some(event) = event else {
                    info!("identification: the import event stream closed");
                    return;
                };
                let events = std::iter::once(event).chain(pending(bus)).collect();
                handle_events(
                    context,
                    &mut queue,
                    &settle_token,
                    &mut settling,
                    &mut checking,
                    events,
                )
                .await;
            }
        }
    }
}

/// The fetch of a pick's cover, as a failed join of its task names it.
const FETCH_COVER: &str = "store the cover of an identification's pick";

/// Fetch a pick's cover beside the queue's runs, holding no slot.
fn fetch_cover(
    context: &Context,
    token: &CancellationToken,
    fetching: &mut JoinSet<()>,
    fetch: crate::pick_cover_fetches::RunningPickCover,
) {
    let import = context.import.clone();
    let token = token.clone();
    #[expect(
        clippy::disallowed_methods,
        reason = "the fetch catches the panics of its download and of its write, and the queue joins every fetch in its set and tells of a failed join"
    )]
    fetching.spawn(async move { import.fetch_pick_cover(fetch, &token).await });
}

/// The events on the bus not yet taken off it.
fn pending(bus: &mut crate::ImportEvents) -> impl Iterator<Item = ImportEvent> + '_ {
    std::iter::from_fn(|| bus.try_recv().ok())
}

/// Start what the queue has room for.
async fn fill_slots(context: &Context, queue: &mut Queue) {
    while let Some(index) = queue.next_waiting() {
        let job = &queue.jobs[index];
        let identity = job.identity.clone();
        let candidate = job.members[0].candidate.clone();
        let class = job.class();
        let key = candidate.key();
        let queued = queue.jobs.len();
        let start = match candidate_run_start(context, &candidate).await {
            Ok(start) => start,
            Err(error) => {
                queue
                    .fail_start(context, &identity, &format!("read what {key} runs from"), &error)
                    .await;
                continue;
            }
        };
        let CandidateRunStart { choices, title_search } = start;
        info!("identification: identifying {key} as {class:?} ({} job(s) on the queue)", queued);
        let run = context.import.new_identification_run();
        match context
            .import
            .start_identification(
                run,
                key.clone(),
                ExtractionSource::Candidate { candidate: candidate.clone() },
                class,
                choices,
                title_search,
            )
            .await
        {
            Ok(true) => {}
            // No source to ask: no run will report, so the job cannot hold a
            // slot. Core refuses to switch every source off, so this is a
            // library that no longer holds the rule: the failure is recorded.
            Ok(false) => {
                let error = crate::ImportError::Internal {
                    detail: "no catalog is switched on to ask".to_string(),
                };
                queue
                    .fail_start(
                        context,
                        &identity,
                        &format!("find a source to ask about {key}"),
                        &error,
                    )
                    .await;
                continue;
            }
            Err(error) => {
                queue
                    .fail_start(
                        context,
                        &identity,
                        &format!("read the sources to ask about {key}"),
                        &error,
                    )
                    .await;
                continue;
            }
        }
        let index = queue
            .index_of_identity(&identity)
            .expect("the job that just started is the one that was selected");
        queue.jobs[index].state =
            JobState::Running { representative: key, run, asks_from: AskFrom::First };
    }
}

#[cfg(test)]
#[path = "queue_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "queue_cancel_tests.rs"]
mod cancel_tests;

#[cfg(test)]
#[path = "queue/pass_tests.rs"]
mod pass_tests;

#[cfg(test)]
#[path = "queue/regrouping_tests.rs"]
mod regrouping_tests;
