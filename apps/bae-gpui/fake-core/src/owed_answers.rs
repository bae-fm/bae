use std::collections::{BTreeMap, BTreeSet};
use std::future::poll_fn;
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
    pub owed: usize,
    pub in_flight: usize,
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
    /// What waits until the reader has caught up with the read.
    followers: Vec<Waker>,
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

/// What a save changes in the fake's reads.
type Change = Box<dyn FnOnce() + Send>;

#[derive(Clone, Copy, PartialEq)]
enum CallKind {
    Command,
    /// A suspending call that opens a read, which the app counts as an unanswered first read
    /// until the call answers.
    OpenRead,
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
    /// The names of the calls that a close of their library leaves running.
    past_close: BTreeSet<String>,
    /// The failure that the next call of each of these names answers.
    refused: BTreeMap<String, BridgeError>,
    /// What the next write of each of these names changes when it succeeds.
    changes: BTreeMap<String, Change>,
    sessions: BTreeSet<usize>,
    closed: bool,
    failure: Option<String>,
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

    fn owes_read(&self, read: &Read) -> bool {
        read.ready && matches!(read.pull, Pull::Waiting(_)) && !self.holds(&read.subscription)
    }

    fn owes_call(&self, call: &Call) -> bool {
        call.waiting.is_some()
            && call.kind != CallKind::UnansweredPicture
            && !self.holds(&call.request)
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
            snapshot.first_answers_awaited += usize::from(awaiting_first_answer);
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
    fn take_unless_in_flight(
        &mut self,
        take: impl FnOnce(&mut Self) -> Option<Waker>,
    ) -> Option<Waker> {
        if self.answer_in_flight() {
            return None;
        }
        take(self)
    }

    /// Offer its answer to the owed read that opened first among those `of`
    /// picks.
    fn take_read(&mut self, of: impl Fn(&Read) -> bool) -> Option<Waker> {
        let (&id, _) = self.reads.iter().find(|(_, read)| self.owes_read(read) && of(read))?;
        let pull = &mut self.reads.get_mut(&id)?.pull;
        let Pull::Waiting(waker) = std::mem::replace(pull, Pull::Offered) else { unreachable!() };
        Some(waker)
    }

    /// The next owed answer to a call.
    fn take_call(&mut self, of: impl Fn(&Call) -> bool) -> Option<Waker> {
        // BTreeMap visits equal requests in arrival order.
        let (&id, _) = self
            .calls
            .iter()
            .filter(|(_, call)| self.owes_call(call) && of(call))
            .min_by_key(|(_, call)| &call.request)?;
        self.calls.get_mut(&id)?.waiting.take()
    }

    fn take_next(&mut self) -> Option<Waker> {
        self.take_unless_in_flight(|state| {
            state.take_read(|_| true).or_else(|| state.take_call(|_| true))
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

    /// Has the next write or refusable read named `name` fail with `error` and change nothing.
    pub fn refuse_next(&self, name: &str, error: BridgeError) {
        self.state.lock().unwrap().refused.insert(name.into(), error);
    }

    /// The failure that a read named `name` answers at once, for one that cannot start.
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
        wake(next)
    }

    /// After draining the window, release one turn when the app's first reads
    /// and images have reached the fake. Idle subscriptions can stay open, and so
    /// can the pictures the fake never answers.
    pub fn settle_step(&self, window_busy: bool, unanswered: usize) -> Result<SettleStep, String> {
        let next = {
            let mut state = self.state.lock().unwrap();
            if let Some(failure) = &state.failure {
                return Err(failure.clone());
            }
            let now = state.snapshot();
            if window_busy
                || now.in_flight > 0
                || unanswered > now.first_answers_awaited + now.images_owed + now.images_unanswered
            {
                return Ok(SettleStep::Waiting);
            }
            state.take_next()
        };
        if let Some(waker) = next {
            waker.wake();
            Ok(SettleStep::Delivered)
        } else if unanswered > self.snapshot().images_unanswered {
            Ok(SettleStep::Waiting)
        } else {
            Ok(SettleStep::Settled)
        }
    }

    /// Infallible bridge methods report late work through the fixture's failure.
    pub(super) fn record_infallible(&self, name: &str) {
        self.record_infallible_with(name, "");
    }

    pub(super) fn record_infallible_with(&self, name: &str, arguments: &str) {
        self.state.lock().unwrap().log_request(&RecordedCall::new(name, arguments), self.session);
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

    fn supplied<T: Clone>(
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
                followers: Vec::new(),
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
        let (answer, followers) = {
            let mut state = self.state.lock().unwrap();
            let read = state.reads.get_mut(&id)?;
            let answer = change(read);
            let followers =
                if read.caught_up() { std::mem::take(&mut read.followers) } else { Vec::new() };
            (answer, followers)
        };
        followers.into_iter().for_each(Waker::wake);
        Some(answer)
    }

    /// Answers once the reader of the read `id` has taken each answer the read owes and pulled
    /// again, or the read has ended. The wait takes no turn in the line and no place in its log.
    pub(super) async fn caught_up(&self, id: usize) {
        await_answer(poll_fn(|cx| match self.state.lock().unwrap().reads.get_mut(&id) {
            Some(read) if !read.caught_up() => {
                read.followers.push(cx.waker().clone());
                Poll::Pending
            }
            _ => Poll::Ready(()),
        }))
        .await
    }

    pub(super) fn end(&self, id: usize) -> Option<RecordedCall> {
        let read = self.state.lock().unwrap().reads.remove(&id)?;
        if let Pull::Waiting(waker) = read.pull {
            waker.wake();
        }
        read.followers.into_iter().for_each(Waker::wake);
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
                wake.extend(read.followers);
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
