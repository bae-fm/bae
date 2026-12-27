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

/// The futures that wait for one thing to happen.
#[derive(Default)]
pub(crate) struct Waiting(RefCell<Vec<Weak<Waiter>>>);

impl Waiting {
    pub(crate) fn wait(&self, ready: bool) -> impl Future<Output = ()> + use<> {
        let waiter = Rc::new(Waiter::default());
        if ready {
            waiter.release();
        } else {
            let mut waiters = self.0.borrow_mut();
            waiters.retain(|waiter| waiter.strong_count() != 0);
            waiters.push(Rc::downgrade(&waiter));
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

    pub(crate) fn release_all(&self) {
        for waiter in self.0.take() {
            if let Some(waiter) = waiter.upgrade() {
                waiter.release();
            }
        }
    }
}

impl Drop for Waiting {
    fn drop(&mut self) {
        self.release_all();
    }
}
