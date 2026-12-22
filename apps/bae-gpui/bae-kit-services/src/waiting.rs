use std::{
    cell::{Cell, RefCell},
    future::{poll_fn, Future},
    rc::{Rc, Weak},
    task::{Poll, Waker},
};

#[derive(Default)]
struct Waiter {
    released: Cell<bool>,
    waker: Cell<Option<Waker>>,
}

impl Waiter {
    fn release(&self) {
        self.released.set(true);
        if let Some(waker) = self.waker.take() {
            waker.wake();
        }
    }
}

pub(crate) struct Waiting<K>(RefCell<Vec<(K, Weak<Waiter>)>>);

impl<K> Default for Waiting<K> {
    fn default() -> Self {
        Self(RefCell::default())
    }
}

impl<K> Waiting<K> {
    pub(crate) fn wait(&self, key: K, ready: bool) -> impl Future<Output = ()> + use<K> {
        let waiter = Rc::new(Waiter::default());
        if ready {
            waiter.release();
        } else {
            let mut waiters = self.0.borrow_mut();
            waiters.retain(|(_, waiter)| waiter.strong_count() != 0);
            waiters.push((key, Rc::downgrade(&waiter)));
        }
        poll_fn(move |cx| {
            if waiter.released.get() {
                Poll::Ready(())
            } else {
                waiter.waker.set(Some(cx.waker().clone()));
                Poll::Pending
            }
        })
    }

    pub(crate) fn release(&self, done: impl Fn(&K) -> bool) {
        self.0.borrow_mut().retain(|(key, waiter)| {
            let Some(waiter) = waiter.upgrade() else { return false };
            if done(key) {
                waiter.release();
                return false;
            }
            true
        });
    }

    pub(crate) fn release_all(&self) {
        self.release(|_| true);
    }
}

impl<K> Drop for Waiting<K> {
    fn drop(&mut self) {
        self.release_all();
    }
}
