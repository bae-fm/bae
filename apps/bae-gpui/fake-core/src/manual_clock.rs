use std::collections::BTreeMap;
use std::future::poll_fn;
use std::sync::{Arc, Mutex};
use std::task::{Poll, Waker};
use std::time::Duration;

/// A test advances the clock after the code under test arms its sleep.
#[derive(Clone, Default)]
pub struct ManualClock(Arc<Mutex<State>>);

#[derive(Default)]
struct State {
    now: Duration,
    begun: usize,
    next_id: usize,
    waits: BTreeMap<usize, (Until, Waker)>,
}

#[derive(Clone, Copy)]
enum Until {
    Time(Duration),
    Sleeps(usize),
}

impl Until {
    fn reached(self, now: Duration, begun: usize) -> bool {
        match self {
            Self::Time(deadline) => deadline <= now,
            Self::Sleeps(count) => count <= begun,
        }
    }
}

impl State {
    fn due(&mut self) -> Vec<Waker> {
        let now = self.now;
        let begun = self.begun;
        self.waits
            .extract_if(.., |_, (until, _)| until.reached(now, begun))
            .map(|(_, (_, waker))| waker)
            .collect()
    }
}

impl ManualClock {
    pub fn now(&self) -> Duration {
        self.0.lock().unwrap().now
    }

    pub fn next_deadline(&self) -> Option<Duration> {
        self.0
            .lock()
            .unwrap()
            .waits
            .values()
            .filter_map(|(until, _)| match until {
                Until::Time(deadline) => Some(*deadline),
                Until::Sleeps(_) => None,
            })
            .min()
    }

    pub fn advance(&self, by: Duration) {
        let due = {
            let mut state = self.0.lock().unwrap();
            state.now += by;
            state.due()
        };
        for waker in due {
            waker.wake();
        }
    }

    pub async fn sleep_until(&self, deadline: Duration) {
        self.wait(Until::Time(deadline)).await;
    }

    pub async fn until_sleeps(&self, count: usize) {
        self.wait(Until::Sleeps(count)).await;
    }

    async fn wait(&self, until: Until) {
        let mut wait = None;
        poll_fn(|cx| {
            let due = {
                let mut state = self.0.lock().unwrap();
                if until.reached(state.now, state.begun) {
                    return Poll::Ready(());
                }
                if let Some(Wait { id, .. }) = &wait {
                    state.waits.get_mut(id).unwrap().1.clone_from(cx.waker());
                    return Poll::Pending;
                }
                state.next_id += 1;
                let id = state.next_id;
                wait = Some(Wait { clock: self, id });
                state.waits.insert(id, (until, cx.waker().clone()));
                if matches!(until, Until::Time(_)) {
                    state.begun += 1;
                }
                state.due()
            };
            for waker in due {
                waker.wake();
            }
            Poll::Pending
        })
        .await
    }
}

struct Wait<'a> {
    clock: &'a ManualClock,
    id: usize,
}

impl Drop for Wait<'_> {
    fn drop(&mut self) {
        self.clock.0.lock().unwrap().waits.remove(&self.id);
    }
}
