use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
    sync::Arc,
};

use bae_gpui_bae_kit::BridgeError;
use gpui::{App, AsyncApp, Task};

use crate::FastStream;

type Listener<V> = dyn Fn(Option<&V>, &mut App);

struct Key<V> {
    value: Option<V>,
    listeners: Vec<Weak<Listener<V>>>,
}

type Keys<V> = Rc<RefCell<HashMap<Vec<u8>, Key<V>>>>;

/// The latest value of each key, published directly to the leaves following it.
pub struct LatestStream<V>(Keys<V>);

impl<V> Clone for LatestStream<V> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<V: Clone + PartialEq + 'static> LatestStream<V> {
    /// Attach a leaf and return what its key holds so it can present it immediately.
    pub fn follow(
        &self,
        key: Vec<u8>,
        receive: impl Fn(Option<&V>, &mut App) + 'static,
    ) -> (Option<V>, ValueFollowing<V>) {
        let listener: Rc<Listener<V>> = Rc::new(receive);
        let mut keys = self.0.borrow_mut();
        let entry =
            keys.entry(key.clone()).or_insert_with(|| Key { value: None, listeners: Vec::new() });
        entry.listeners.push(Rc::downgrade(&listener));
        (entry.value.clone(), ValueFollowing { keys: Rc::downgrade(&self.0), key, listener })
    }

    /// Open a feed whose typed changes the caller divides into byte keys and values.
    pub fn feed<S: FastStream>(
        source: Arc<S>,
        split: impl Fn(S::Change) -> (Vec<u8>, Option<V>) + 'static,
        mut on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Self, LatestFeed<V>) {
        let stream = Self(Rc::default());
        let read = stream.clone();
        let pull = source.clone();
        let cancel = Rc::new(Cancel(Cell::new(Some(Box::new(move || source.cancel())))));
        let on_end = cancel.clone();
        let task = cx.spawn(async move |app| {
            loop {
                match pull.clone().next().await {
                    Ok(changes) => app.update(|cx| {
                        for change in changes {
                            if on_end.is_cancelled() {
                                break;
                            }
                            let (key, value) = split(change);
                            read.take(key, value, cx);
                        }
                    }),
                    Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => break,
                    Err(error) => app.update(|cx| on_error(error, cx)),
                }
                if on_end.is_cancelled() {
                    break;
                }
            }
            on_end.run();
            app.update(|cx| deliver(read.clear(), None, cx));
        });
        let feed =
            LatestFeed { stream: stream.clone(), cancel, app: cx.to_async(), task: Some(task) };
        (stream, feed)
    }

    fn take(&self, key: Vec<u8>, value: Option<V>, cx: &mut App) {
        let listeners = {
            let mut keys = self.0.borrow_mut();
            let entry = keys
                .entry(key.clone())
                .or_insert_with(|| Key { value: None, listeners: Vec::new() });
            if entry.value == value {
                remove_unheld(&mut keys, &key);
                return;
            }
            entry.value = value.clone();
            let listeners = entry.listeners.clone();
            remove_unheld(&mut keys, &key);
            listeners
        };
        deliver(listeners, value.as_ref(), cx);
    }

    fn clear(&self) -> Vec<Weak<Listener<V>>> {
        let mut keys = self.0.borrow_mut();
        let listeners = keys
            .values_mut()
            .filter_map(|entry| entry.value.take().map(|_| entry.listeners.clone()))
            .flatten()
            .collect();
        keys.retain(|_, entry| !entry.listeners.is_empty());
        listeners
    }
}

fn remove_unheld<V>(keys: &mut HashMap<Vec<u8>, Key<V>>, key: &[u8]) {
    if keys.get(key).is_some_and(|entry| entry.value.is_none() && entry.listeners.is_empty()) {
        keys.remove(key);
    }
}

fn deliver<V>(listeners: Vec<Weak<Listener<V>>>, value: Option<&V>, cx: &mut App) {
    for listener in listeners {
        if let Some(listener) = listener.upgrade() {
            listener(value, cx);
        }
    }
}

/// Releasing the follower detaches the leaf before it can use another key.
pub struct ValueFollowing<V> {
    keys: Weak<RefCell<HashMap<Vec<u8>, Key<V>>>>,
    key: Vec<u8>,
    listener: Rc<Listener<V>>,
}

impl<V> Drop for ValueFollowing<V> {
    fn drop(&mut self) {
        if let Some(keys) = self.keys.upgrade() {
            let mut keys = keys.borrow_mut();
            if let Some(entry) = keys.get_mut(&self.key) {
                let listener = Rc::downgrade(&self.listener);
                entry.listeners.retain(|candidate| !candidate.ptr_eq(&listener));
                remove_unheld(&mut keys, &self.key);
            }
        }
    }
}

struct Cancel(Cell<Option<Box<dyn FnOnce()>>>);

impl Cancel {
    fn run(&self) {
        if let Some(cancel) = self.0.take() {
            cancel();
        }
    }

    fn is_cancelled(&self) -> bool {
        let cancel = self.0.take();
        let cancelled = cancel.is_none();
        self.0.set(cancel);
        cancelled
    }
}

/// The active pull loop. Dropping it cancels the source synchronously.
pub struct LatestFeed<V: Clone + PartialEq + 'static> {
    stream: LatestStream<V>,
    cancel: Rc<Cancel>,
    app: AsyncApp,
    task: Option<Task<()>>,
}

impl<V: Clone + PartialEq + 'static> Drop for LatestFeed<V> {
    fn drop(&mut self) {
        self.cancel.run();
        drop(self.task.take());
        let listeners = self.stream.clear();
        if !listeners.is_empty() {
            let app = self.app.clone();
            self.app
                .foreground_executor()
                .spawn(async move {
                    app.update(|cx| deliver(listeners, None, cx));
                })
                .detach();
        }
    }
}
