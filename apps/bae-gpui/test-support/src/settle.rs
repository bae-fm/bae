use std::time::{Duration, Instant};

use bae_gpui_bae_kit_views::{
    test_work::{TestWork, Work},
    view_work_counter::ViewWorkCounter,
};
use bae_gpui_fake_core::{FakeSettlingLimit, OwedAnswers, SettleStep};
use gpui::{App, AppContext, BackgroundExecutor, HeadlessAppContext, TestAppContext};

const FRAME: Duration = Duration::from_nanos(16_666_667);
/// How long a wait gives the app over one answer of the fake, in wall time. A picture decodes
/// on a worker thread, which waits for a core: in a CI run on a busy box, four pictures that
/// decode in 0.1 s each on a free one took more than 5 s.
const ANSWER_LIMIT: Duration = Duration::from_secs(30);
/// The answers that a wait takes at most: more are those of an app that asks without end.
const MOST_ANSWERS: usize = 1000;
/// How far a wait advances GPUI's manual clock for the app's frames and timers.
const CLOCK_LIMIT: Duration = Duration::from_secs(5);

pub struct HeldCommand<'a> {
    pub call: &'a str,
    pub work: &'a str,
}

/// What a settle waits for.
#[derive(Clone, Copy)]
enum Until<'a> {
    /// A test's settle, which runs a countdown to its end.
    CountdownsEnd,
    /// A shot's picture, taken once the screen has its values, while a countdown still counts and
    /// with the command `held` running where there is one, and no call of another name
    /// unanswered.
    Shown(Option<&'a HeldCommand<'a>>),
}

pub struct Settling {
    pending: TestWork,
    line: OwedAnswers,
    /// The wall clock that times each answer.
    clock: Box<dyn Fn() -> Instant>,
}

impl Settling {
    pub fn install(cx: &mut App, line: OwedAnswers) -> Self {
        cx.background_executor().allow_parking();
        Self { pending: TestWork::install(cx), line, clock: Box::new(Instant::now) }
    }

    /// Time each answer on `clock` in place of the computer's.
    pub fn with_clock(mut self, clock: impl Fn() -> Instant + 'static) -> Self {
        self.clock = Box::new(clock);
        self
    }

    pub fn wait(
        &self,
        cx: &TestAppContext,
        unanswered: impl Fn(&App) -> usize,
    ) -> Result<(), String> {
        self.wait_with_frame_interval(cx, FRAME, unanswered)
    }

    pub fn wait_with_frame_interval(
        &self,
        cx: &TestAppContext,
        frame_interval: Duration,
        unanswered: impl Fn(&App) -> usize,
    ) -> Result<(), String> {
        self.pump(&cx.executor(), frame_interval, Until::CountdownsEnd, |frame| {
            cx.update(|cx| self.app_step(cx, &unanswered, frame))
        })
    }

    /// Wait in the offscreen context before the shots runner records its frame.
    pub fn wait_for_shot(
        &self,
        cx: &mut HeadlessAppContext,
        held: Option<&HeldCommand<'_>>,
        unanswered: impl Fn(&App) -> usize,
    ) -> Result<(), String> {
        let executor = cx.background_executor().clone();
        self.pump(&executor, FRAME, Until::Shown(held), |frame| {
            cx.update(|cx| {
                flush_effects(cx);
                self.app_step(cx, &unanswered, frame)
            })
        })
    }

    fn app_step(&self, cx: &mut App, unanswered: &impl Fn(&App) -> usize, frame: bool) -> usize {
        if frame {
            deliver_frames(cx, &self.pending.pending());
        }
        unanswered(cx)
    }

    fn pump(
        &self,
        executor: &BackgroundExecutor,
        frame_interval: Duration,
        until: Until<'_>,
        mut app: impl FnMut(bool) -> usize,
    ) -> Result<(), String> {
        let started = executor.now();
        let mut limit =
            FakeSettlingLimit::new(ANSWER_LIMIT, &self.line, MOST_ANSWERS, (self.clock)());
        // How long the answer that the wait is on has left.
        let left = |limit: &mut FakeSettlingLimit| {
            let wall = (self.clock)();
            limit.current(wall).saturating_duration_since(wall)
        };
        loop {
            while executor.tick() {
                if left(&mut limit).is_zero() {
                    return Err(limit.at_the_end(format!(
                        "GPUI did not park; pending {:?}, fake {:?}",
                        self.pending.pending(),
                        self.line.snapshot(),
                    )));
                }
            }

            let unanswered = app(false);
            let pending = self.pending.pending();
            let pictures = pending.iter().filter(|(_, work)| *work == Work::Picture).count();
            let now = executor.now();
            let tick = pending
                .iter()
                .filter_map(|(_, work)| match work {
                    Work::Frame(_) => Some(frame_interval),
                    Work::Timer(end) => Some(end.saturating_duration_since(now)),
                    // A shot shows a countdown as it stands, so its wait leaves the clock
                    // short of the next second.
                    Work::Countdown(end) => matches!(until, Until::CountdownsEnd)
                        .then(|| end.saturating_duration_since(now)),
                    _ => None,
                })
                .min();

            if left(&mut limit).is_zero() {
                return Err(limit.at_the_end(format!(
                    "The app exceeded its settling deadline. {unanswered} first reads, pending {pending:?}, fake {:?}",
                    self.line.snapshot(),
                )));
            }

            match self.line.settle_step(unanswered + pictures)? {
                SettleStep::Delivered => continue,
                SettleStep::Settled if self.work_is_quiet(&pending, until) => {
                    // Test mode flushes its dirty windows at the end of App::update.
                    if !executor.tick()
                        && self.line.settle_step(app(false))? == SettleStep::Settled
                        && self.work_is_quiet(&self.pending.pending(), until)
                    {
                        return Ok(());
                    }
                    continue;
                }
                _ => {}
            }
            if let Some(step) =
                tick.filter(|_| now - started < CLOCK_LIMIT && !left(&mut limit).is_zero())
            {
                executor.advance_clock(step);
                if step == frame_interval {
                    app(true);
                }
                continue;
            }
            let fake = self.line.snapshot();
            let outside_fake = unanswered + pictures
                > fake.first_answers_awaited
                    + fake.images_owed
                    + fake.images_unanswered
                    + fake.reads_unanswered
                || (pending.iter().any(|(_, work)| *work == Work::Command)
                    && fake.pending_calls.is_empty()
                    && fake.in_flight == 0
                    && fake.first_answers_awaited == 0);
            if !outside_fake {
                return Err(format!(
                    "The app did not settle. {unanswered} first reads, pending {pending:?}, fake {fake:?}",
                ));
            }
            // GPUI's test scheduler unparks this thread when an external wake queues work.
            // Waiting here keeps the manual clock under the harness's control.
            std::thread::park_timeout(left(&mut limit));
        }
    }

    fn work_is_quiet(&self, pending: &[(String, Work)], until: Until<'_>) -> bool {
        let (held, waited): (_, Vec<_>) = match until {
            Until::CountdownsEnd => (None, pending.iter().collect()),
            Until::Shown(held) => {
                let waited = pending.iter();
                (held, waited.filter(|(_, work)| !matches!(work, Work::Countdown(_))).collect())
            }
        };
        let Some(held) = held else { return waited.is_empty() };
        let calls = self.line.snapshot().pending_calls;
        matches!(waited.as_slice(), [(name, Work::Command)] if name == held.work)
            && self.line.is_held(held.call)
            && !calls.is_empty()
            && calls.iter().all(|call| call.name == held.call)
    }
}

/// Run the effects that wait for an `App` update to end, among them the release of the views a
/// draw dropped, which ends their reads. `TestAppContext::update` runs them, and
/// `HeadlessAppContext::update` runs none.
fn flush_effects(cx: &mut App) {
    // GPUI has no public flush, and making an entity is an update that does nothing else.
    drop(cx.new(|_| ()));
}

fn deliver_frames(cx: &mut App, pending: &[(String, Work)]) {
    for handle in cx.windows() {
        if !pending.iter().any(|(_, work)| *work == Work::Frame(handle.window_id())) {
            continue;
        }
        handle
            .update(cx, |_, window, cx| {
                let callbacks = window.simulate_next_frame(cx);
                ViewWorkCounter::callbacks(window, cx, callbacks);
            })
            .expect("the pending frame belongs to an open window");
    }
}
