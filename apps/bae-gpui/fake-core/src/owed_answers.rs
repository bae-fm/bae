use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::future::{poll_fn, Future};
use std::sync::{Arc, Mutex};
use std::task::{Poll, Waker};

use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_store::await_answer;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct RecordedCall {
    pub name: String,
    pub arguments: String,
}

impl RecordedCall {
    pub fn new(name: &str, arguments: &str) -> Self {
        Self { name: name.into(), arguments: arguments.into() }
    }
}

impl std::fmt::Display for RecordedCall {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}({})", self.name, self.arguments)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenFakeRead {
    pub id: usize,
    pub subscription: RecordedCall,
    pub session_id: Option<usize>,
    pub awaiting_first_answer: bool,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct FakeSettling {
    pub open_reads: Vec<OpenFakeRead>,
    pub pending_calls: Vec<RecordedCall>,
    pub first_answers_awaited: usize,
    pub images_owed: usize,
    /// The pictures asked for that the fake never answers.
    pub images_unanswered: usize,
    /// The open reads whose first answer the fake never gives.
    pub reads_unanswered: usize,
    pub owed: usize,
    pub in_flight: usize,
}

impl FakeSettling {
    /// How many of the app's unanswered reads and pictures wait in the fake: those it still
    /// owes a first answer and those it never answers.
    pub fn accounted_for(&self) -> usize {
        self.first_answers_awaited
            + self.images_owed
            + self.images_unanswered
            + self.reads_unanswered
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum SettleStep {
    Waiting,
    Delivered,
    Settled,
}

pub(super) enum Pull {
    Idle,
    Waiting(Waker),
    Offered,
    Taken,
}

pub(super) struct Read {
    pub subscription: RecordedCall,
    pub first: bool,
    pub pull: Pull,
    pub ready: bool,
    session: Option<usize>,
}

impl Read {
    fn in_flight(&self) -> bool {
        matches!(self.pull, Pull::Offered | Pull::Taken)
    }

    /// Whether the reader has taken each answer the read owed and pulled again.
    fn caught_up(&self) -> bool {
        !self.ready && !self.in_flight()
    }
}

/// How many of the answers that the line handed on last it names.
const LAST_ANSWERED: usize = 10;

/// What a save changes in the fake's reads.
type Change = Box<dyn FnOnce() + Send>;

#[derive(Clone, Copy, PartialEq)]
enum CallKind {
    Command,
    /// A suspending call that opens a read, which the app counts as an unanswered first read
    /// until the call answers.
    OpenRead,
    /// A suspending call that the line owes once the reader of the read with this id has
    /// taken each answer the read owes and pulled again, or the read has ended.
    OnceCaughtUp(usize),
    Picture,
    /// A picture that never arrives, which the app settles around.
    UnansweredPicture,
}

struct Call {
    request: RecordedCall,
    session: Option<usize>,
    kind: CallKind,
    // The test takes the waker when it releases the answer.
    waiting: Option<Waker>,
}

#[derive(Default)]
struct State {
    log: Vec<RecordedCall>,
    reads: BTreeMap<usize, Read>,
    calls: BTreeMap<usize, Call>,
    held: BTreeSet<String>,
    /// The names of the reads that never get a first answer.
    never_answered: BTreeSet<String>,
    /// The names of the calls that a close of their library leaves running.
    past_close: BTreeSet<String>,
    /// The failure that the next call of each of these names answers.
    refused: BTreeMap<String, BridgeError>,
    /// What the next write of each of these names changes when it succeeds.
    changes: BTreeMap<String, Change>,
    sessions: BTreeSet<usize>,
    closed: bool,
    failure: Option<String>,
    /// How many answers [`Self::take_next`] has handed on.
    answers_handed_on: usize,
    /// The calls and reads that [`Self::take_next`] answered last, the latest last.
    last_answered: VecDeque<RecordedCall>,
}

impl State {
    fn log_request(&mut self, request: &RecordedCall, session: Option<usize>) -> bool {
        self.log.push(request.clone());
        if self.closed || session.is_some_and(|id| !self.sessions.contains(&id)) {
            self.failure.get_or_insert_with(|| format!("The fake received {request} after close"));
            return false;
        }
        true
    }

    fn record(
        &mut self,
        request: &RecordedCall,
        session: Option<usize>,
    ) -> Result<usize, BridgeError> {
        self.log_request(request, session).then_some(self.log.len()).ok_or(BridgeError::Cancelled)
    }

    fn holds(&self, request: &RecordedCall) -> bool {
        self.held.contains(&request.name)
    }

    /// Whether `read` waits for a first answer that it never gets.
    fn never_answers(&self, read: &Read) -> bool {
        read.first && self.never_answered.contains(&read.subscription.name)
    }

    fn owes_read(&self, read: &Read) -> bool {
        read.ready
            && matches!(read.pull, Pull::Waiting(_))
            && !self.holds(&read.subscription)
            && !self.never_answers(read)
    }

    fn owes_call(&self, call: &Call) -> bool {
        let ready = match call.kind {
            CallKind::OnceCaughtUp(id) => self.reads.get(&id).is_none_or(Read::caught_up),
            CallKind::UnansweredPicture => false,
            CallKind::Command | CallKind::OpenRead | CallKind::Picture => true,
        };
        call.waiting.is_some() && ready && !self.holds(&call.request)
    }

    fn snapshot(&self) -> FakeSettling {
        let mut snapshot = FakeSettling::default();
        for (&id, read) in &self.reads {
            let awaiting_first_answer = read.first && matches!(read.pull, Pull::Waiting(_));
            snapshot.open_reads.push(OpenFakeRead {
                id,
                subscription: read.subscription.clone(),
                session_id: read.session,
                awaiting_first_answer,
            });
            let never = awaiting_first_answer && self.never_answers(read);
            snapshot.first_answers_awaited += usize::from(awaiting_first_answer && !never);
            snapshot.reads_unanswered += usize::from(never);
            snapshot.owed += usize::from(self.owes_read(read));
            snapshot.in_flight += usize::from(read.in_flight());
        }
        for call in self.calls.values() {
            snapshot.first_answers_awaited +=
                usize::from(call.kind == CallKind::OpenRead && call.waiting.is_some());
            if call.waiting.is_some() {
                snapshot.pending_calls.push(call.request.clone());
            } else {
                snapshot.in_flight += 1;
            }
            if self.owes_call(call) {
                snapshot.owed += 1;
                snapshot.images_owed += usize::from(call.kind == CallKind::Picture);
            }
            snapshot.images_unanswered += usize::from(call.kind == CallKind::UnansweredPicture);
        }
        snapshot
    }

    fn answer_in_flight(&self) -> bool {
        self.reads.values().any(Read::in_flight) || self.calls.values().any(|c| c.waiting.is_none())
    }

    /// Offer the answer `take` picks, unless an answer is in flight.
    fn take_unless_in_flight<T>(&mut self, take: impl FnOnce(&mut Self) -> Option<T>) -> Option<T> {
        if self.answer_in_flight() {
            return None;
        }
        take(self)
    }

    /// Offer its answer to the owed read that opened first among those `of`
    /// picks.
    fn take_read(&mut self, of: impl Fn(&Read) -> bool) -> Option<(RecordedCall, Waker)> {
        let (&id, _) = self.reads.iter().find(|(_, read)| self.owes_read(read) && of(read))?;
        let read = self.reads.get_mut(&id)?;
        let Pull::Waiting(waker) = std::mem::replace(&mut read.pull, Pull::Offered) else {
            unreachable!()
        };
        Some((read.subscription.clone(), waker))
    }

    /// The next owed answer to a call.
    fn take_call(&mut self, of: impl Fn(&Call) -> bool) -> Option<(RecordedCall, Waker)> {
        // BTreeMap visits equal requests in arrival order.
        let (&id, _) = self
            .calls
            .iter()
            .filter(|(_, call)| self.owes_call(call) && of(call))
            .min_by_key(|(_, call)| &call.request)?;
        let call = self.calls.get_mut(&id)?;
        Some((call.request.clone(), call.waiting.take()?))
    }

    fn take_next(&mut self) -> Option<Waker> {
        self.take_unless_in_flight(|state| {
            let (answered, waker) =
                state.take_read(|_| true).or_else(|| state.take_call(|_| true))?;
            state.answers_handed_on += 1;
            if state.last_answered.len() == LAST_ANSWERED {
                state.last_answered.pop_front();
            }
            state.last_answered.push_back(answered);
            Some(waker)
        })
    }
}

/// Wake the reader of an offered answer, and say whether there was one.
fn wake(offered: Option<Waker>) -> bool {
    offered.map(Waker::wake).is_some()
}

/// The host and its sessions share one queue and one call log.
#[derive(Clone, Default)]
pub struct OwedAnswers {
    state: Arc<Mutex<State>>,
    session: Option<usize>,
}

impl OwedAnswers {
    pub fn calls(&self) -> Vec<RecordedCall> {
        self.state.lock().unwrap().log.clone()
    }

    /// Each call of `name` so far.
    pub fn calls_of(&self, name: &str) -> Vec<RecordedCall> {
        let calls = self.calls().into_iter();
        calls.filter(|call| call.name == name).collect()
    }

    /// The arguments of each call of `name` so far.
    pub fn arguments(&self, name: &str) -> Vec<String> {
        self.calls_of(name).into_iter().map(|call| call.arguments).collect()
    }

    /// How many calls of `name` there are so far.
    pub fn call_count(&self, name: &str) -> usize {
        self.calls_of(name).len()
    }

    pub fn snapshot(&self) -> FakeSettling {
        self.state.lock().unwrap().snapshot()
    }

    pub fn check_for_failure(&self) -> Result<(), String> {
        match &self.state.lock().unwrap().failure {
            Some(message) => Err(message.clone()),
            None => Ok(()),
        }
    }

    /// Has the next write, refusable read or wait for a read to catch up named `name` fail
    /// with `error` and change nothing.
    pub fn refuse_next(&self, name: &str, error: BridgeError) {
        self.state.lock().unwrap().refused.insert(name.into(), error);
    }

    /// The failure that [`Self::refuse_next`] set for `name`, which the read or call of that
    /// name takes as it answers.
    pub(super) fn take_refusal(&self, name: &str) -> Option<BridgeError> {
        self.state.lock().unwrap().refused.remove(name)
    }

    /// Has the next write named `name` run `change` as it makes its change,
    /// which queues the reads' new values as the bridge's save does.
    pub fn change_on_next_write(&self, name: &str, change: impl FnOnce() + Send + 'static) {
        self.state.lock().unwrap().changes.insert(name.into(), Box::new(change));
    }

    /// Keeps the answers of the calls and reads named `name` from the app until
    /// [`Self::release`].
    pub fn hold(&self, name: &str) {
        self.state.lock().unwrap().held.insert(name.into());
    }

    /// [`Self::hold`], for a call whose answer reaches the app after its library closed: core
    /// closes a library once its running calls have ended, so such a call is not cancelled.
    pub fn hold_past_close(&self, name: &str) {
        let mut state = self.state.lock().unwrap();
        state.held.insert(name.into());
        state.past_close.insert(name.into());
    }

    /// Keeps each read named `name` without a first answer, which the app settles around, as
    /// it does around a picture that never arrives.
    pub fn never_answer(&self, name: &str) {
        self.state.lock().unwrap().never_answered.insert(name.into());
    }

    pub fn release(&self, name: &str) {
        self.state.lock().unwrap().held.remove(name);
    }

    pub fn is_held(&self, name: &str) -> bool {
        self.state.lock().unwrap().held.contains(name)
    }

    pub fn hand_on_next(&self) -> bool {
        let next = self.state.lock().unwrap().take_next();
        wake(next)
    }

    /// Hand on the owed answers one at a time until there is none. Returns what
    /// `drawn` reads before the first answer and after each one, so `drawn`
    /// first runs the app until it waits.
    pub fn drawn_at_each_answer<T>(&self, mut drawn: impl FnMut() -> T) -> Vec<T> {
        let mut steps = vec![drawn()];
        while self.hand_on_next() {
            steps.push(drawn());
        }
        steps
    }

    /// Hand on an answer that a read or a call of `operation` owes, ahead of
    /// the answers owed before it.
    pub fn hand_on(&self, operation: &str) -> bool {
        let next = self.state.lock().unwrap().take_unless_in_flight(|state| {
            state
                .take_read(|read| read.subscription.name == operation)
                .or_else(|| state.take_call(|call| call.request.name == operation))
        });
        wake(next.map(|(_, waker)| waker))
    }

    /// How many answers [`Self::hand_on_next`] and [`Self::settle_step`] have handed on.
    pub(super) fn answers_handed_on(&self) -> usize {
        self.state.lock().unwrap().answers_handed_on
    }

    /// The last ten calls and reads that [`Self::hand_on_next`] and [`Self::settle_step`]
    /// answered, the latest last.
    pub(super) fn last_answered(&self) -> Vec<RecordedCall> {
        self.state.lock().unwrap().last_answered.iter().cloned().collect()
    }

    /// After draining the window, release one turn when the app's first reads
    /// and images have reached the fake. Idle subscriptions can stay open, and so
    /// can the pictures and first reads the fake never answers.
    pub fn settle_step(&self, unanswered: usize) -> Result<SettleStep, String> {
        let next = {
            let mut state = self.state.lock().unwrap();
            if let Some(failure) = &state.failure {
                return Err(failure.clone());
            }
            let now = state.snapshot();
            if now.in_flight > 0 || unanswered > now.accounted_for() {
                return Ok(SettleStep::Waiting);
            }
            state.take_next()
        };
        if let Some(waker) = next {
            waker.wake();
            Ok(SettleStep::Delivered)
        } else {
            let now = self.snapshot();
            Ok(if unanswered > now.images_unanswered + now.reads_unanswered {
                SettleStep::Waiting
            } else {
                SettleStep::Settled
            })
        }
    }

    /// Infallible bridge methods report late work through the fixture's failure.
    pub(super) fn record_infallible(&self, name: &str) {
        self.record_infallible_with(name, "");
    }

    pub(super) fn record_infallible_with(&self, name: &str, arguments: &str) {
        self.state.lock().unwrap().log_request(&RecordedCall::new(name, arguments), self.session);
    }

    /// Log the release of something the app held, which may come after its library closed.
    pub(super) fn record_release(&self, name: &str, arguments: &str) {
        self.state.lock().unwrap().log.push(RecordedCall::new(name, arguments));
    }

    pub(super) fn record(&self, request: &RecordedCall) -> Result<(), BridgeError> {
        self.state.lock().unwrap().record(request, self.session)?;
        Ok(())
    }

    pub(super) fn begin_session(&self, request: &RecordedCall) -> Result<Self, BridgeError> {
        let mut state = self.state.lock().unwrap();
        let id = state.record(request, self.session)?;
        state.sessions.insert(id);
        Ok(Self { state: self.state.clone(), session: Some(id) })
    }

    pub(super) fn unexpected(&self, request: RecordedCall) -> ! {
        let message = format!("The test supplied no answer for {request}");
        {
            let mut state = self.state.lock().unwrap();
            state.log.push(request);
            state.failure.get_or_insert_with(|| message.clone());
        }
        panic!("{message}");
    }

    /// [`Self::call`] for a method whose fake may hold no answer: a call without one fails the
    /// test with its name and arguments.
    pub(super) async fn answer<T: Clone>(
        &self,
        name: &str,
        arguments: &str,
        answer: &Option<Result<T, BridgeError>>,
    ) -> Result<T, BridgeError> {
        self.call(name, arguments, || self.supplied(name, arguments, answer)).await
    }

    /// [`Self::answer`] for a save, which answers when [`Self::write`] does.
    pub(super) async fn write_answer<T: Clone>(
        &self,
        name: &str,
        arguments: &str,
        answer: &Option<Result<T, BridgeError>>,
    ) -> Result<T, BridgeError> {
        self.write(name, arguments, || self.supplied(name, arguments, answer)).await
    }

    /// The `answer` to the call `name` that a test supplied; a call without one fails the test.
    pub(super) fn supplied<T: Clone>(
        &self,
        name: &str,
        arguments: &str,
        answer: &Option<Result<T, BridgeError>>,
    ) -> Result<T, BridgeError> {
        answer.clone().unwrap_or_else(|| self.unexpected(RecordedCall::new(name, arguments)))
    }

    /// [`Self::call`] for a suspending call that opens a read, which a settle wait counts among
    /// the first answers it awaits.
    pub(super) async fn open_read<T>(
        &self,
        name: &str,
        arguments: &str,
        answer: impl FnOnce() -> Result<T, BridgeError>,
    ) -> Result<T, BridgeError> {
        let _ticket =
            self.wait_for_answer(RecordedCall::new(name, arguments), CallKind::OpenRead).await?;
        answer()
    }

    pub async fn call<T>(
        &self,
        name: &str,
        arguments: &str,
        answer: impl FnOnce() -> Result<T, BridgeError>,
    ) -> Result<T, BridgeError> {
        let _ticket =
            self.wait_for_answer(RecordedCall::new(name, arguments), CallKind::Command).await?;
        answer()
    }

    /// [`Self::call`] answering `answer`, as a future that owns what it needs, for a fake
    /// whose method returns it.
    pub(super) fn call_owned<T>(
        &self,
        name: &'static str,
        arguments: String,
        answer: Result<T, BridgeError>,
    ) -> impl Future<Output = Result<T, BridgeError>> {
        let line = self.clone();
        async move { line.call(name, &arguments, || answer).await }
    }

    /// A save: give it its turn to make its change, then hand on the queued reads before it
    /// answers, a failed change's error included.
    pub(super) async fn write<T>(
        &self,
        name: &str,
        arguments: &str,
        change: impl FnOnce() -> Result<T, BridgeError>,
    ) -> Result<T, BridgeError> {
        let ticket =
            self.wait_for_answer(RecordedCall::new(name, arguments), CallKind::Command).await?;
        let (refused, changes) = {
            let mut state = self.state.lock().unwrap();
            (state.refused.remove(name), state.changes.remove(name))
        };
        let result = match refused {
            Some(error) => Err(error),
            None => change(),
        };
        // Outside the lock: the change queues the reads' values on this line.
        if let (Ok(_), Some(changes)) = (&result, changes) {
            changes();
        }
        let mut queued = false;
        await_answer(poll_fn(|cx| {
            let mut state = self.state.lock().unwrap();
            let reads_waiting = state.reads.values().any(|read| state.owes_read(read));
            let Some(call) = state.calls.get_mut(&ticket.id) else {
                return Poll::Ready(Err(BridgeError::Cancelled));
            };
            if !queued && reads_waiting {
                call.waiting = Some(cx.waker().clone());
                queued = true;
            }
            if let Some(waker) = &mut call.waiting {
                waker.clone_from(cx.waker());
                Poll::Pending
            } else {
                Poll::Ready(Ok(()))
            }
        }))
        .await?;
        result
    }

    /// [`Self::call`] for a suspending call that core answers once the app has taken what the
    /// read `id` shows: the line owes its answer once the reader has caught up with the read.
    pub(super) async fn call_once_caught_up(
        &self,
        id: usize,
        name: &str,
        answer: impl FnOnce() -> Result<(), BridgeError>,
    ) -> Result<(), BridgeError> {
        let request = RecordedCall::new(name, "");
        let _ticket = self.wait_for_answer(request, CallKind::OnceCaughtUp(id)).await?;
        answer()
    }

    pub async fn image<T>(
        &self,
        name: &str,
        arguments: &str,
        answer: impl FnOnce() -> Result<T, BridgeError>,
    ) -> Result<T, BridgeError> {
        let _ticket =
            self.wait_for_answer(RecordedCall::new(name, arguments), CallKind::Picture).await?;
        answer()
    }

    /// A read of a picture that never arrives: it ends when the fake closes.
    pub(super) async fn unanswered_image<T>(
        &self,
        name: &str,
        arguments: &str,
    ) -> Result<T, BridgeError> {
        let request = RecordedCall::new(name, arguments);
        let _ticket = self.wait_for_answer(request, CallKind::UnansweredPicture).await?;
        unreachable!("the fake offers this call no answer")
    }

    pub(super) async fn answer_open(&self, request: RecordedCall) -> Result<Self, BridgeError> {
        let ticket = self.wait_for_answer(request, CallKind::Command).await?;
        let mut state = self.state.lock().unwrap();
        if state.closed {
            return Err(BridgeError::Cancelled);
        }
        state.sessions.insert(ticket.id);
        Ok(Self { state: self.state.clone(), session: Some(ticket.id) })
    }

    async fn wait_for_answer(
        &self,
        request: RecordedCall,
        kind: CallKind,
    ) -> Result<Ticket<'_>, BridgeError> {
        let mut ticket = None;
        await_answer(poll_fn(|cx| {
            let mut state = self.state.lock().unwrap();
            if let Some(Ticket { id, .. }) = &ticket {
                match state.calls.get_mut(id) {
                    None => return Poll::Ready(Err(BridgeError::Cancelled)),
                    Some(Call { waiting: None, .. }) => {
                        return Poll::Ready(Ok(ticket.take().unwrap()))
                    }
                    Some(Call { waiting: Some(waker), .. }) => waker.clone_from(cx.waker()),
                }
            } else {
                let id = state.record(&request, self.session)?;
                state.calls.insert(
                    id,
                    Call {
                        request: request.clone(),
                        session: self.session,
                        kind,
                        waiting: Some(cx.waker().clone()),
                    },
                );
                ticket = Some(Ticket { line: self, id });
            }
            Poll::Pending
        }))
        .await
    }

    pub(super) fn subscribe(&self, request: RecordedCall, first: bool) -> usize {
        let mut state = self.state.lock().unwrap();
        let active = state.log_request(&request, self.session);
        let id = state.log.len();
        if !active {
            return id;
        }
        state.reads.insert(
            id,
            Read {
                subscription: request,
                session: self.session,
                first,
                ready: false,
                pull: Pull::Idle,
            },
        );
        id
    }

    pub(super) fn start_pull(&self, id: usize) -> Result<(), BridgeError> {
        let mut state = self.state.lock().unwrap();
        let subscription = &state.log[id - 1];
        let request = RecordedCall::new(&format!("{}.next", subscription.name), "");
        state.record(&request, self.session)?;
        Ok(())
    }

    pub(super) fn read<T>(&self, id: usize, change: impl FnOnce(&mut Read) -> T) -> Option<T> {
        self.state.lock().unwrap().reads.get_mut(&id).map(change)
    }

    pub(super) fn end(&self, id: usize) -> Option<RecordedCall> {
        let read = self.state.lock().unwrap().reads.remove(&id)?;
        if let Pull::Waiting(waker) = read.pull {
            waker.wake();
        }
        Some(read.subscription)
    }

    /// Close a handle's work, or the fixture when called on the host's line.
    pub fn close(&self) {
        let mut wake = Vec::new();
        {
            let mut state = self.state.lock().unwrap();
            if let Some(id) = self.session {
                state.sessions.remove(&id);
            } else {
                state.closed = true;
                state.sessions.clear();
            }
            for (_, read) in state
                .reads
                .extract_if(.., |_, r| self.session.is_none() || self.session == r.session)
            {
                if let Pull::Waiting(waker) = read.pull {
                    wake.push(waker);
                }
            }
            let State { calls, past_close, .. } = &mut *state;
            for (_, call) in calls.extract_if(.., |_, c| {
                self.session.is_none()
                    || self.session == c.session && !past_close.contains(&c.request.name)
            }) {
                wake.extend(call.waiting);
            }
        }
        for waker in wake {
            waker.wake();
        }
    }
}

// The call leaves the line on return, including when its future is dropped.
struct Ticket<'a> {
    line: &'a OwedAnswers,
    id: usize,
}

impl Drop for Ticket<'_> {
    fn drop(&mut self) {
        self.line.state.lock().unwrap().calls.remove(&self.id);
    }
}
