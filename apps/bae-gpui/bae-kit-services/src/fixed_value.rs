use std::{
    future::poll_fn,
    sync::{Arc, Mutex},
    task::{Poll, Waker},
};

use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_store::PulledValues;

enum Read<V> {
    /// The value is still to be given.
    Unanswered(V),
    /// The value is given, and whoever waits for a next one.
    Answered(Option<Waker>),
    Ended,
}

/// A fixed screen answer for previews and tests: `value` once, and no next value until the read
/// ends.
pub fn fixed_value<V: Send + 'static>(value: V) -> Arc<PulledValues<V>> {
    let read = Arc::new(Mutex::new(Read::Unanswered(value)));
    let end = read.clone();
    PulledValues::new(
        move || {
            let read = read.clone();
            poll_fn(move |cx| {
                let mut read = read.lock().unwrap();
                match std::mem::replace(&mut *read, Read::Ended) {
                    Read::Unanswered(value) => {
                        *read = Read::Answered(None);
                        Poll::Ready(Ok(value))
                    }
                    Read::Answered(_) => {
                        *read = Read::Answered(Some(cx.waker().clone()));
                        Poll::Pending
                    }
                    Read::Ended => Poll::Ready(Err(BridgeError::Cancelled)),
                }
            })
        },
        move || {
            let ended = std::mem::replace(&mut *end.lock().unwrap(), Read::Ended);
            if let Read::Answered(Some(waiter)) = ended {
                waiter.wake();
            }
            std::future::ready(Ok(()))
        },
    )
}
