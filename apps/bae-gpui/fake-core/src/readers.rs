use std::sync::{Arc, Weak};

use bae_gpui_bae_kit::BridgeError;

use crate::PullQueue;

/// The open reads of one value, which each hear what it answers from now on.
pub(crate) struct Readers<T>(Vec<Weak<PullQueue<T>>>);

impl<T> Default for Readers<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T: Clone> Readers<T> {
    pub(crate) fn add(&mut self, read: &Arc<PullQueue<T>>) {
        self.0.push(Arc::downgrade(read));
    }

    /// Owe `answer` to each live read, and forget the released ones.
    pub(crate) fn owe(&mut self, answer: Result<T, BridgeError>) {
        self.0.retain(|read| {
            let Some(read) = read.upgrade() else { return false };
            read.owe(answer.clone());
            true
        });
    }
}
