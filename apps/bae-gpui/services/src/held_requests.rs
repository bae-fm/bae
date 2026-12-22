use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};

use gpui::App;

type Listener<Request> = dyn Fn(&Request, &mut App);

/// Dropping the listener ends its delivery.
#[must_use]
pub struct RequestListener<Request> {
    _receive: Rc<Listener<Request>>,
}

struct Held<Request> {
    listeners: Vec<Weak<Listener<Request>>>,
    waiting: Option<(u64, Request)>,
    last_sent: u64,
}

/// Sends live requests to the listeners. While none listen, the latest
/// request waits for the next listener to take it.
pub struct HeldRequests<Request>(Rc<RefCell<Held<Request>>>);

impl<Request> Default for HeldRequests<Request> {
    fn default() -> Self {
        Self(Rc::new(RefCell::new(Held { listeners: Vec::new(), waiting: None, last_sent: 0 })))
    }
}

impl<Request: 'static> HeldRequests<Request> {
    pub fn listen(
        &self,
        receive: impl Fn(&Request, &mut App) + 'static,
        cx: &mut App,
    ) -> RequestListener<Request> {
        let receive: Rc<Listener<Request>> = Rc::new(receive);
        let listener = Rc::downgrade(&receive);
        let mut held = self.0.borrow_mut();
        held.listeners.push(listener.clone());
        if let Some((sequence, request)) = held.waiting.take() {
            self.deliver(sequence, request, vec![listener], cx);
        }
        RequestListener { _receive: receive }
    }

    pub fn send(&self, request: Request, cx: &mut App) {
        let mut held = self.0.borrow_mut();
        held.last_sent += 1;
        let sequence = held.last_sent;
        held.listeners.retain(|listener| listener.strong_count() > 0);
        if held.listeners.is_empty() {
            held.waiting = Some((sequence, request));
        } else {
            self.deliver(sequence, request, held.listeners.clone(), cx);
        }
    }

    fn deliver(
        &self,
        sequence: u64,
        request: Request,
        listeners: Vec<Weak<Listener<Request>>>,
        cx: &mut App,
    ) {
        let held = Rc::downgrade(&self.0);
        cx.defer(move |cx| {
            let Some(held) = held.upgrade() else { return };
            let mut listeners = listeners.iter().filter_map(Weak::upgrade).collect::<Vec<_>>();
            if listeners.is_empty() {
                let mut held = held.borrow_mut();
                listeners.extend(held.listeners.iter().filter_map(Weak::upgrade));
                if listeners.is_empty() {
                    if sequence == held.last_sent {
                        held.waiting = Some((sequence, request));
                    }
                    return;
                }
            }
            for listener in listeners {
                listener(&request, cx);
            }
        });
    }
}
