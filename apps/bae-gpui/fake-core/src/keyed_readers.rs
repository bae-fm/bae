use std::sync::{Arc, Weak};

use bae_gpui_bae_kit::BridgeError;

use crate::PullQueue;

/// The live reads a fixture can answer again, by what each asked.
pub(crate) struct KeyedReaders<K, V>(Vec<(K, Weak<PullQueue<V>>)>);

impl<K, V> Default for KeyedReaders<K, V> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<K: PartialEq, V: Clone> KeyedReaders<K, V> {
    /// `read` asks `key` now, in place of what it asked before.
    pub(crate) fn point(&mut self, key: K, read: &Arc<PullQueue<V>>) {
        let weak = Arc::downgrade(read);
        self.0.retain(|(_, prior)| prior.strong_count() > 0 && !prior.ptr_eq(&weak));
        self.0.push((key, weak));
    }

    /// Owe `answer` to each live read of `key`.
    pub(crate) fn owe(&mut self, key: &K, answer: V) {
        self.owe_each(key, || Ok(answer.clone()));
    }

    /// Fail each live read of `key` with `error`.
    pub(crate) fn fail(&mut self, key: &K, error: BridgeError) {
        self.owe_each(key, || Err(error.clone()));
    }

    /// Owe `answer`, which may be a failure, to each live read of `key`.
    pub(crate) fn owe_answer(&mut self, key: &K, answer: Result<V, BridgeError>) {
        self.owe_each(key, || answer.clone());
    }

    fn owe_each(&mut self, key: &K, answer: impl Fn() -> Result<V, BridgeError>) {
        self.0.retain(|(asked, read)| {
            let Some(read) = read.upgrade() else { return false };
            if asked == key {
                read.owe(answer());
            }
            true
        });
    }
}
