use std::sync::{Arc, Weak};

use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_store::PulledValues;

use crate::{OwedAnswers, PullQueue};

/// A fixture value and the subscriptions that follow it.
pub(super) struct SessionRead<T> {
    value: Result<T, BridgeError>,
    readers: Vec<Weak<PullQueue<T>>>,
}

impl<T: Clone + Send + 'static> SessionRead<T> {
    pub(super) fn new(value: Result<T, BridgeError>) -> Self {
        Self { value, readers: Vec::new() }
    }

    pub(super) fn get(&self) -> Result<T, BridgeError> {
        self.value.clone()
    }

    pub(super) fn subscribe(&mut self, line: &OwedAnswers, name: &str) -> Arc<PulledValues<T>> {
        let read = PullQueue::new(line, name);
        read.owe(self.get());
        self.readers.push(Arc::downgrade(&read));
        PulledValues::map(read, std::convert::identity)
    }

    /// What the reads that start from now on answer. The reads already running hear nothing of it.
    pub(super) fn answer_next(&mut self, answer: Result<T, BridgeError>) {
        self.value = answer;
    }

    pub(super) fn publish(&mut self, value: T) {
        self.deliver(Ok(value));
    }

    /// Fails the subscriptions that follow the value, which a new one still
    /// reads.
    pub(super) fn fail(&mut self, error: BridgeError) {
        self.readers.retain(|weak| {
            let Some(read) = weak.upgrade() else { return false };
            read.owe(Err(error.clone()));
            true
        });
    }

    pub(super) fn deliver(&mut self, answer: Result<T, BridgeError>) {
        self.value = answer;
        let answer = self.value.clone();
        self.readers.retain(|weak| {
            let Some(read) = weak.upgrade() else { return false };
            read.owe(answer.clone());
            true
        });
    }
}

impl<T: Clone + PartialEq + Send + 'static> SessionRead<T> {
    pub(super) fn change<R>(
        &mut self,
        edit: impl FnOnce(&mut T) -> Result<R, BridgeError>,
    ) -> Result<R, BridgeError> {
        let mut value = self.get()?;
        let result = edit(&mut value)?;
        if self.value.as_ref() != Ok(&value) {
            self.publish(value);
        }
        Ok(result)
    }
}
