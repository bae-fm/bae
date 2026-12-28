//! Callers of one key take turns, so that the first does the work several of
//! them want at once and the rest take what it came to: from where it kept it,
//! or from what it left in the turn.

use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Arc, Mutex, Weak};

use tokio::sync::{Mutex as TurnLock, OwnedMutexGuard};

/// The lock of each key some caller holds or waits for, with what an earlier
/// holder left in it.
type Locks<K, V> = HashMap<K, Weak<TurnLock<Option<V>>>>;

/// The turns callers take at each key. Whoever does a kind of work holds one
/// beside what it keeps of the work's answers.
pub struct KeyedTurns<K, V = ()> {
    name: &'static str,
    locks: Mutex<Locks<K, V>>,
}

/// One caller's turn at a key, until dropped.
pub struct Turn<V = ()> {
    left: OwnedMutexGuard<Option<V>>,
}

impl<V> Turn<V> {
    /// What an earlier caller left for those waiting on its turn.
    pub fn left(&self) -> Option<&V> {
        self.left.as_ref()
    }

    /// Leave `value` for the callers waiting at this key, which lasts while
    /// any of them holds or waits for the key's turn.
    pub fn leave(&mut self, value: V) {
        *self.left = Some(value);
    }
}

impl<K: Eq + Hash, V> KeyedTurns<K, V> {
    pub fn new(name: &'static str) -> Self {
        Self { name, locks: Mutex::new(Locks::new()) }
    }

    /// Wait until no other caller has `key`'s turn. A caller looks for the
    /// answer once it has the turn, and keeps or leaves the answer it gets
    /// before dropping it, so a caller after it finds one, or does the work
    /// itself where it failed. Dropping the future gives up the caller's
    /// place.
    pub async fn take(&self, key: K) -> Turn<V> {
        let lock = {
            let mut locks =
                self.locks.lock().unwrap_or_else(|_| panic!("{} mutex poisoned", self.name));
            locks.retain(|_, lock| lock.strong_count() > 0);
            locks.get(&key).and_then(Weak::upgrade).unwrap_or_else(|| {
                let lock = Arc::new(TurnLock::new(None));
                locks.insert(key, Arc::downgrade(&lock));
                lock
            })
        };
        Turn { left: lock.lock_owned().await }
    }
}
