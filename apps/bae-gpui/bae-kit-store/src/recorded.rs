use std::{
    future::poll_fn,
    sync::{Arc, Mutex, Weak},
    task::{Poll, Waker},
};

type Waiter = Mutex<Option<Waker>>;

struct Record<V> {
    value: V,
    revision: u64,
    waiters: Vec<Weak<Waiter>>,
}

/// A fixture or session can record a change from a worker. Waiting tasks
/// wake after the new value is available.
pub struct Recorded<V>(Arc<Mutex<Record<V>>>);

impl<V> Clone for Recorded<V> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<V> Recorded<V> {
    pub fn new(value: V) -> Self {
        Self(Arc::new(Mutex::new(Record { value, revision: 0, waiters: Vec::new() })))
    }

    pub fn change<R>(&self, change: impl FnOnce(&mut V) -> R) -> R {
        change_record(&self.0, change)
    }
}

fn change_record<V, R>(record: &Mutex<Record<V>>, change: impl FnOnce(&mut V) -> R) -> R {
    let (result, waiters) = {
        let mut record = record.lock().unwrap();
        let result = change(&mut record.value);
        record.revision = record.revision.wrapping_add(1);
        (result, std::mem::take(&mut record.waiters))
    };
    for waiter in waiters.into_iter().filter_map(|waiter| waiter.upgrade()) {
        let waker = waiter.lock().unwrap().take();
        if let Some(waker) = waker {
            waker.wake();
        }
    }
    result
}

impl<V: Clone> Recorded<V> {
    pub fn snapshot(&self) -> (u64, V) {
        let record = self.0.lock().unwrap();
        (record.revision, record.value.clone())
    }

    pub async fn changed_since(&self, revision: u64) -> (u64, V) {
        let waiter = Arc::new(Waiter::default());
        poll_fn(|cx| {
            let mut record = self.0.lock().unwrap();
            if record.revision != revision {
                return Poll::Ready((record.revision, record.value.clone()));
            }
            let mut waker = waiter.lock().unwrap();
            if let Some(waker) = waker.as_mut() {
                waker.clone_from(cx.waker());
            } else {
                record.waiters.retain(|waiter| waiter.strong_count() != 0);
                record.waiters.push(Arc::downgrade(&waiter));
                *waker = Some(cx.waker().clone());
            }
            Poll::Pending
        })
        .await
    }
}

/// The outstanding first answers, changed requests and commands of one session.
#[derive(Clone)]
pub struct UnansweredCount(Recorded<usize>);

impl Default for UnansweredCount {
    fn default() -> Self {
        Self(Recorded::new(0))
    }
}

impl UnansweredCount {
    pub fn value(&self) -> usize {
        self.snapshot().1
    }

    pub fn snapshot(&self) -> (u64, usize) {
        self.0.snapshot()
    }

    pub async fn changed_since(&self, revision: u64) -> (u64, usize) {
        self.0.changed_since(revision).await
    }

    pub fn begin(&self) -> PendingAnswer {
        self.0.change(|count| *count += 1);
        let Recorded(record) = &self.0;
        PendingAnswer(Arc::downgrade(record))
    }
}

/// The operation stops counting when it finishes or its owner abandons it.
pub struct PendingAnswer(Weak<Mutex<Record<usize>>>);

impl Drop for PendingAnswer {
    fn drop(&mut self) {
        if let Some(record) = self.0.upgrade() {
            change_record(&record, |count| *count -= 1);
        }
    }
}
