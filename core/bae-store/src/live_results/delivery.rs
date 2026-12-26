//! What a store's live reads have yet to deliver to the screens, which a save
//! and a wait for one read's request wait for, in every build. In debug builds
//! the same parts also make the store's counts (`counting`, spec §11.5).
//!
//! A read delivers one result at a time. Its part ([`Undelivered`]) goes with
//! the value until the reader that applies it asks for the next one, through
//! each reader that passes it on. A save's wait ([`Delivered`]) gives each
//! screen read one sender of a channel, which the read keeps until a run of
//! its query takes it into that run's part. The wait for the request a read
//! was set last gives that one read such a sender, which the read keeps until
//! a run answers the request. A wait ends once each of its senders has
//! dropped: with its part, or with its read.

use super::counting::{self, ScreenPull};
use coven::task::{Bug, BugSinkRef};
use std::convert::Infallible;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use tokio::sync::mpsc;

/// Whether a commit has marked one live query to run again, asked from any
/// thread.
pub type Marked = Box<dyn Fn() -> bool + Send + Sync>;

/// What a wait has of one read: it waits until the value drops.
type Waiter = Arc<mpsc::Sender<Infallible>>;

/// Locks `mutex`. Each change under these locks moves senders and sets flags,
/// so a poisoned one says nothing about them, and the drops that take a lock
/// must not panic.
fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The changes of one store on their way to its screens: the screen reads a
/// save waits for, and in debug builds the counts of the parts.
#[derive(Clone)]
pub struct UndeliveredChanges {
    tally: counting::Tally,
    screens: Arc<Mutex<Screens>>,
    /// Where a bug in how a read is given to the screens goes.
    bugs: BugSinkRef,
}

#[derive(Default)]
struct Screens {
    /// The reads that feed a screen.
    reads: Vec<Weak<Read>>,
    /// Whether the library closed, so that no read keeps a save waiting.
    closed: bool,
    /// The waits of the saves under way, for a test to name what one hangs on.
    #[cfg(any(test, feature = "test-utils"))]
    saves: Vec<(&'static str, Weak<Vec<WaitedRead>>)>,
}

impl UndeliveredChanges {
    /// No changes, for a store to own and hand to each
    /// [`LiveResults`](super::LiveResults) over its queries, reporting a
    /// bug to `bugs`, the app's crash reporter.
    pub fn new(bugs: BugSinkRef) -> Self {
        Self { tally: counting::Tally::new(), screens: Arc::default(), bugs }
    }

    /// One change of core's own, on its way from now until the part drops.
    pub fn start(&self) -> Undelivered {
        Undelivered { _tally: self.tally.core_part(), deliveries: Vec::new() }
    }

    /// The share of one live read, whose query coven counts as `waits` says;
    /// `None` for a read with no live query. The read is core's until
    /// [`ReadDelivery::hand_to_app`].
    pub fn read(&self, waits: Option<coven::ReaderWaits>) -> ReadDelivery {
        ReadDelivery(Arc::new(Read {
            tally: self.tally.read(waits),
            screens: Arc::clone(&self.screens),
            bugs: Arc::clone(&self.bugs),
            delivering: Mutex::new(Delivering {
                marked: None,
                screen: None,
                open: Some(Open {
                    run: Run::NotBegun,
                    waiting: Vec::new(),
                    // A new query has its first request to answer.
                    request: Asked { revision: 0, unanswered: Some(Unanswered::default()) },
                    parts: Vec::new(),
                }),
            }),
        }))
    }

    /// The wait of the save `call` for the changes marked until now: it
    /// resolves once each screen read that has one of them to deliver has
    /// given the app its new result and the app has asked for the next one.
    /// A read that runs again after this call for a later commit is waited
    /// for no longer than the run that began after the call.
    pub fn delivered(&self, call: &'static str) -> Delivered {
        let reads: Vec<Arc<Read>> =
            locked(&self.screens).reads.iter().filter_map(Weak::upgrade).collect();
        let (sender, receiver) = mpsc::channel(1);
        let waited: Arc<Vec<WaitedRead>> =
            Arc::new(reads.iter().filter_map(|read| read.wait_on(&sender)).collect());
        #[cfg(any(test, feature = "test-utils"))]
        {
            let mut screens = locked(&self.screens);
            screens.saves.retain(|(_, waited)| waited.strong_count() > 0);
            screens.saves.push((call, Arc::downgrade(&waited)));
        }
        #[cfg(not(any(test, feature = "test-utils")))]
        let _ = call;
        Delivered { receiver, waited }
    }

    /// The library closes: no read keeps a save waiting from now on.
    pub fn close(&self) {
        let reads = {
            let mut screens = locked(&self.screens);
            screens.closed = true;
            std::mem::take(&mut screens.reads)
        };
        for read in reads.iter().filter_map(Weak::upgrade) {
            read.end();
        }
    }

    /// Each save that waits, with the reads it still waits for.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn saves_waiting(&self) -> Vec<(&'static str, Vec<String>)> {
        locked(&self.screens)
            .saves
            .iter()
            .filter_map(|(call, waited)| Some((*call, waiting_for(&waited.upgrade()?))))
            .filter(|(_, reads)| !reads.is_empty())
            .collect()
    }

    /// Run `save` while `next` pulls a live read as an app's pull loop does,
    /// which a save that changes the read waits for. Answers what `save`
    /// answered and the values pulled meanwhile. A save that does not return
    /// panics with the reads each waiting save waits for.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn save_while_pulling<R, T, E, Pull>(
        &self,
        save: impl std::future::Future<Output = R>,
        next: impl Fn() -> Pull,
    ) -> (R, Vec<T>)
    where
        E: std::fmt::Debug,
        Pull: std::future::Future<Output = Result<T, E>>,
    {
        let mut save = std::pin::pin!(save);
        let mut pulled = Vec::new();
        let answer = tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
            loop {
                tokio::select! {
                    biased;
                    answer = &mut save => return answer,
                    value = next() => pulled.push(value.expect("the pull reads")),
                }
            }
        })
        .await
        .unwrap_or_else(|_| panic!("the save did not return: {:?}", self.saves_waiting()));
        (answer, pulled)
    }

    /// [`Self::save_while_pulling`] for a test that checks that `save` returns
    /// only once the app took what `save` changed of the read and asked past
    /// it. Answers what `save` answered and what the app took.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn save_after_the_app_takes<R, T, E, Pull>(
        &self,
        save: impl std::future::Future<Output = R>,
        next: impl Fn() -> Pull,
    ) -> (R, T)
    where
        E: std::fmt::Debug,
        Pull: std::future::Future<Output = Result<T, E>>,
    {
        let mut save = std::pin::pin!(save);
        let taken = tokio::select! {
            biased;
            _ = &mut save => panic!("the save returned before the app took what it changed"),
            value = next() => value.expect("the pull reads"),
        };
        tokio::select! {
            biased;
            _ = &mut save => panic!("the save returned before the app asked past what it took"),
            () = std::future::ready(()) => {}
        }
        let (answer, _) = self.save_while_pulling(save, next).await;
        (answer, taken)
    }

    /// How many parts there are, of every kind. coven's handle counts the
    /// marked queries itself, so they are not among these.
    #[cfg(debug_assertions)]
    pub fn count(&self) -> usize {
        self.tally.count()
    }

    /// How much core still works on that will change what the app sees
    /// without the app doing anything: core's own parts, those of the screen
    /// reads the app pulls, and the marked queries whose reader waits.
    #[cfg(debug_assertions)]
    pub fn core_works(&self) -> usize {
        self.tally.core_works()
    }

    /// Resolves once no part is left. A test with no live query of its own
    /// waits for this before it reads a row.
    #[cfg(all(debug_assertions, any(test, feature = "test-utils")))]
    pub async fn none_left(&self) {
        self.tally.none_left().await;
    }
}

/// One live read, as its results are delivered.
struct Read {
    tally: counting::ReadTally,
    screens: Arc<Mutex<Screens>>,
    bugs: BugSinkRef,
    delivering: Mutex<Delivering>,
}

/// Where a read's delivery stands, and the saves that wait for it.
struct Delivering {
    /// Whether a commit has marked the read's query to run again; `None` for a
    /// read of no live query.
    marked: Option<Marked>,
    /// Where the read's rows show, which has a save wait for it; `None` for a
    /// read that no save waits for.
    screen: Option<Screen>,
    /// `None` once the read ended, from when it keeps no save waiting.
    open: Option<Open>,
}

/// Where the rows of a read that a save waits for show.
enum Screen {
    /// The read is the screen read of this name, which the app pulls.
    Own(&'static str),
    /// The rows show in the screen read `of`, as its `read`.
    Part { of: Arc<Read>, read: &'static str },
}

impl Screen {
    /// The name the log of a save that waits long gives the read; `None` while
    /// the app pulls no read that shows the rows.
    fn name(&self) -> Option<String> {
        match self {
            Self::Own(name) => Some((*name).to_string()),
            Self::Part { of, read } => match &locked(&of.delivering).screen {
                Some(Self::Own(name)) => Some(format!("{name} {read}")),
                Some(Self::Part { .. }) | None => None,
            },
        }
    }
}

/// What a read that has not ended keeps for the waits.
struct Open {
    run: Run,
    /// The saves that wait for the run under way, or between two runs for the
    /// next one.
    waiting: Vec<Waiter>,
    /// The request of the read's query set last.
    request: Asked,
    /// The parts of the read's results that still exist, the latest last.
    parts: Vec<Weak<Delivery>>,
}

impl Open {
    /// Has `waiter` wait until the app has asked past the read's last result:
    /// `None` when the app has done so.
    fn wait_on_last_part(&self, waiter: Waiter) -> Option<()> {
        let part = self.parts.last()?.upgrade()?;
        locked(&part.0).push(waiter);
        Some(())
    }
}

/// A request set on a read's query.
struct Asked {
    revision: u64,
    /// `None` once a run has given a result that answers the request.
    unanswered: Option<Unanswered>,
}

/// What a request has while no run has answered it.
#[derive(Default)]
struct Unanswered {
    /// The request's part of the store's count, since coven counts the queries
    /// a write changed and not those a new request reruns. `None` for a new
    /// query's first request, which the part of its first value counts.
    _count: Option<counting::TallyPart>,
    /// The waits for the answer.
    waiters: Vec<Waiter>,
}

/// Where the runs of a read's query stand.
enum Run {
    /// No run has begun, so the screen shows no row of the read.
    NotBegun,
    /// No run is under way. The next run is `owed` when the reader dropped a
    /// result because its request was replaced.
    Between { owed: bool },
    /// A run is under way, and these saves asked since it began.
    UnderWay { asked_during: Vec<Waiter> },
}

/// What a wait that sends on `sender` has of one read, and what tells it
/// whether the read still has it.
fn waiter(sender: &mpsc::Sender<Infallible>) -> (Waiter, Weak<mpsc::Sender<Infallible>>) {
    let waiter = Arc::new(sender.clone());
    let kept = Arc::downgrade(&waiter);
    (waiter, kept)
}

impl Read {
    /// Has a save that sends on `sender` wait for this read, when it has a
    /// change to deliver: `None` when the save does not wait for it.
    fn wait_on(&self, sender: &mpsc::Sender<Infallible>) -> Option<WaitedRead> {
        let mut delivering = locked(&self.delivering);
        let delivering = &mut *delivering;
        let name = delivering.screen.as_ref()?.name()?;
        let open = delivering.open.as_mut()?;
        let (waiter, kept) = waiter(sender);
        match &mut open.run {
            // Its first run reads what is committed, and the screen shows no
            // row of it yet.
            Run::NotBegun => return None,
            Run::UnderWay { asked_during } => asked_during.push(waiter),
            Run::Between { owed } => {
                if *owed || delivering.marked.as_ref().is_some_and(|marked| marked()) {
                    open.waiting.push(waiter);
                } else {
                    open.wait_on_last_part(waiter)?;
                }
            }
        }
        Some(WaitedRead { name, waiter: kept })
    }

    /// Has a wait that sends on `sender` wait for the answer to this read's
    /// request: `None` when there is nothing to wait for.
    fn wait_for_request(&self, sender: &mpsc::Sender<Infallible>) -> Option<WaitedRead> {
        let mut delivering = locked(&self.delivering);
        let delivering = &mut *delivering;
        let name = delivering.screen.as_ref()?.name()?;
        let open = delivering.open.as_mut()?;
        let (waiter, kept) = waiter(sender);
        match &mut open.request.unanswered {
            Some(unanswered) => unanswered.waiters.push(waiter),
            None => open.wait_on_last_part(waiter)?,
        }
        Some(WaitedRead { name, waiter: kept })
    }

    fn end(&self) {
        // The senders the read keeps drop with `open`, and those in its parts
        // are dropped here.
        let open = locked(&self.delivering).open.take();
        for part in open.iter().flat_map(|open| &open.parts).filter_map(Weak::upgrade) {
            locked(&part.0).clear();
        }
    }
}

/// One live read's share of its store's [`UndeliveredChanges`].
#[derive(Clone)]
pub struct ReadDelivery(Arc<Read>);

impl ReadDelivery {
    /// One change's part of the read's share, from now until the part drops.
    pub fn part(&self) -> Undelivered {
        Undelivered { _tally: self.0.tally.part(), deliveries: Vec::new() }
    }

    /// The app pulls this read: from now on its parts and its marked query wait
    /// for the app's turn while no pull is under way.
    pub fn hand_to_app(&self) {
        self.0.tally.hand_to_app();
    }

    /// [`Self::hand_to_app`] for a live read whose rows the app shows: it is
    /// the screen read `screen` from now on, which a save waits for.
    pub fn hand_to_app_as(&self, screen: &'static str) {
        self.hand_to_app();
        self.show_in(Screen::Own(screen));
    }

    /// This read, core's in the counts, reads rows that the screen read
    /// `screen` shows, as its `read`, so that a save waits for it once the app
    /// pulls `screen`.
    pub fn feeds(&self, screen: &ReadDelivery, read: &'static str) {
        self.show_in(Screen::Part { of: Arc::clone(&screen.0), read });
    }

    fn show_in(&self, screen: Screen) {
        {
            let mut delivering = locked(&self.0.delivering);
            if let Some(first) = &delivering.screen {
                let bug = Bug::new(
                    "give a live read to a screen read",
                    format!(
                        "one live read was given to two screen reads, {:?} and {:?}",
                        first.name(),
                        screen.name()
                    ),
                );
                drop(delivering);
                coven::task::report(self.0.bugs.as_ref(), &bug);
                return;
            }
            delivering.screen = Some(screen);
        }
        let closed = {
            let mut screens = locked(&self.0.screens);
            screens.reads.retain(|read| read.strong_count() > 0);
            if !screens.closed {
                screens.reads.push(Arc::downgrade(&self.0));
            }
            screens.closed
        };
        if closed {
            self.0.end();
        }
    }

    /// A pull of the app's begins, and lasts until the returned guard drops.
    pub fn pull(&self) -> ScreenPull {
        self.0.tally.pull()
    }

    /// Sets the request of the read's query through `set`, which answers the
    /// revision whose result will answer the request. A new request counts as
    /// a change on its way until a run answers it. The read's lock spans
    /// `set`, so that no run answers a new revision before the read has it as
    /// unanswered.
    pub(crate) fn set_request<E>(&self, set: impl FnOnce() -> Result<u64, E>) -> Result<u64, E> {
        let mut delivering = locked(&self.0.delivering);
        let revision = set()?;
        if let Some(Open { request, .. }) = &mut delivering.open {
            if revision != request.revision {
                request.revision = revision;
                let count = self.0.tally.part();
                request.unanswered.get_or_insert_default()._count = Some(count);
            }
        }
        Ok(revision)
    }

    /// The wait for the answer to the request set last: it resolves once the
    /// app has taken a result that answers it, or a newer request's, and has
    /// asked for the next one. There is nothing to wait for once the app has
    /// done so, once the read ended, and while the app pulls no read that
    /// shows the rows.
    pub fn request_delivered(&self) -> Delivered {
        let (sender, receiver) = mpsc::channel(1);
        let waited = Arc::new(self.0.wait_for_request(&sender).into_iter().collect());
        Delivered { receiver, waited }
    }

    /// The read's query answers whether a commit has marked it with `marked`.
    pub(super) fn follows(&self, marked: Marked) {
        locked(&self.0.delivering).marked = Some(marked);
    }

    /// A run of the read's query begins, and the saves that waited for it wait
    /// for its result.
    pub(super) fn begin_run(&self) -> RunUnderWay<'_> {
        if let Some(open) = &mut locked(&self.0.delivering).open {
            open.run = Run::UnderWay { asked_during: Vec::new() };
        }
        RunUnderWay { read: self, finished: false }
    }

    /// The reader dropped the result of `part` because its request was
    /// replaced: the screen still shows older rows, so the saves that waited
    /// for the result wait for the next run.
    pub(crate) fn refused(&self, part: Option<Undelivered>) {
        let Some(part) = part else { return };
        let mut waiters = Vec::new();
        for delivery in &part.deliveries {
            waiters.append(&mut locked(&delivery.0));
        }
        let mut delivering = locked(&self.0.delivering);
        // An ended read delivers nothing more, so its saves stop waiting.
        let Some(open) = &mut delivering.open else { return };
        match &mut open.run {
            Run::UnderWay { asked_during } => asked_during.append(&mut waiters),
            run => {
                *run = Run::Between { owed: true };
                open.waiting.append(&mut waiters);
            }
        }
    }

    /// The read is cancelled, its query ended or it dropped: it delivers
    /// nothing more, and keeps no save waiting.
    pub fn end(&self) {
        self.0.end();
    }
}

/// One run of a read's query. A run that drops unfinished panicked, which
/// ends the read.
pub(super) struct RunUnderWay<'a> {
    read: &'a ReadDelivery,
    finished: bool,
}

impl RunUnderWay<'_> {
    /// The run returned, with a result that answers the request of revision
    /// `answers` or with none, and gives the part of the result's waits. A save
    /// that asked while the run was under way takes the next run instead when a
    /// commit marked the query during it. A run with no result, which equals
    /// the last, leaves its saves with the last result's part while that
    /// exists, since the screen may not show it yet. The waits for the request
    /// set last stay until a result answers it, which neither a run with no
    /// result nor the result of a request replaced during the run does.
    pub(super) fn finish(mut self, answers: Option<u64>) -> Option<Undelivered> {
        self.finished = true;
        let read = &self.read.0;
        let mut delivering = locked(&read.delivering);
        let delivering = &mut *delivering;
        let Some(open) = &mut delivering.open else {
            return answers.map(|_| self.read.part());
        };
        let asked_during = match std::mem::replace(&mut open.run, Run::Between { owed: false }) {
            Run::UnderWay { asked_during } => asked_during,
            Run::NotBegun | Run::Between { .. } => {
                unreachable!("a run under way leaves its read so until it finishes")
            }
        };
        let mut waiters = std::mem::take(&mut open.waiting);
        if delivering.marked.as_ref().is_some_and(|marked| marked()) {
            open.waiting = asked_during;
        } else {
            waiters.extend(asked_during);
        }
        open.parts.retain(|part| part.strong_count() > 0);
        let Some(revision) = answers else {
            if let Some(last) = open.parts.last().and_then(Weak::upgrade) {
                locked(&last.0).append(&mut waiters);
            }
            return None;
        };
        // Counted before the request's part drops, so that the store's count
        // never reaches none in between.
        let tally = read.tally.part();
        if revision == open.request.revision {
            if let Some(unanswered) = open.request.unanswered.take() {
                waiters.extend(unanswered.waiters);
            }
        }
        let delivery = Arc::new(Delivery(Mutex::new(waiters)));
        open.parts.push(Arc::downgrade(&delivery));
        Some(Undelivered { _tally: tally, deliveries: vec![delivery] })
    }
}

impl Drop for RunUnderWay<'_> {
    fn drop(&mut self) {
        if !self.finished {
            self.read.end();
        }
    }
}

/// The waits for one result to reach the app.
struct Delivery(Mutex<Vec<Waiter>>);

/// One change's part of its store's [`UndeliveredChanges`], from its making
/// until it is dropped. A result that two readers each pass on has one part
/// for each, so the clone of a part counts too.
#[derive(Clone)]
pub struct Undelivered {
    _tally: counting::TallyPart,
    /// The results the part stands for, whose waits last until it drops.
    deliveries: Vec<Arc<Delivery>>,
}

impl Undelivered {
    /// This part stands for `other`'s results too, as the part of a value that
    /// takes another's place does, or of a value made from several results.
    pub fn take_over(&mut self, other: Undelivered) {
        self.deliveries.extend(other.deliveries);
    }

    /// The one part of `newer` and `older`, standing for the results of both.
    pub fn joined(newer: Option<Self>, older: Option<Self>) -> Option<Self> {
        match (newer, older) {
            (Some(mut newer), Some(older)) => {
                newer.take_over(older);
                Some(newer)
            }
            (newer, older) => newer.or(older),
        }
    }
}

impl std::fmt::Debug for Undelivered {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Undelivered")
    }
}

/// One screen read a wait is for.
struct WaitedRead {
    name: String,
    /// Gone once the wait no longer is for the read.
    waiter: Weak<mpsc::Sender<Infallible>>,
}

fn waiting_for(waited: &[WaitedRead]) -> Vec<String> {
    waited
        .iter()
        .filter(|read| read.waiter.strong_count() > 0)
        .map(|read| read.name.clone())
        .collect()
}

/// One wait for screen reads to deliver: a save's, from
/// [`UndeliveredChanges::delivered`], or one for a read's request, from
/// [`ReadDelivery::request_delivered`].
pub struct Delivered {
    receiver: mpsc::Receiver<Infallible>,
    waited: Arc<Vec<WaitedRead>>,
}

impl Delivered {
    /// Resolves once each read the wait is for has delivered or ended. A call
    /// that is dropped loses nothing.
    pub async fn wait(&mut self) {
        // Nothing can be sent: the channel ends with its last sender.
        let None = self.receiver.recv().await;
    }

    /// The names of the screen reads the wait is still for.
    pub fn waiting_for(&self) -> Vec<String> {
        waiting_for(&self.waited)
    }
}

#[cfg(test)]
#[path = "delivery_tests.rs"]
mod tests;
