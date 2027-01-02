//! The progress an open, a close or a setup of the fake core reports.

use std::sync::{Arc, Mutex, Weak};

use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_services::{LibraryClosing, LibraryOpening};

use crate::{FakeStream, OwedAnswers};

pub struct FakeOpening(pub(super) Progress);
pub struct FakeClosing(pub(super) Progress);
pub type FakeSteps = FakeStream<BridgeFastValueChange>;

impl LibraryOpening for FakeOpening {
    type Steps = FakeSteps;

    fn feed_open_steps(&self) -> Arc<Self::Steps> {
        self.0.feed("feed_open_steps")
    }
}

impl LibraryClosing for FakeClosing {
    type Steps = FakeSteps;

    fn feed_closing_steps(&self) -> Arc<Self::Steps> {
        self.0.feed("feed_closing_steps")
    }
}

impl FakeClosing {
    /// Writes the steps that a close or a removal runs.
    pub(super) fn write_steps(&self, steps: &[BridgeClosingProgress]) {
        let steps = steps.iter().cloned();
        self.0.publish(steps.map(|progress| BridgeFastValue::ClosingStep { progress }));
    }
}

pub(super) struct Progress {
    line: OwedAnswers,
    latest: Mutex<Weak<FakeSteps>>,
}

impl Progress {
    pub(super) fn new(line: &OwedAnswers, name: &str) -> Self {
        line.record_infallible(name);
        Self::part(line)
    }

    /// The progress that a part of a larger object reports, which no call made alone.
    pub(super) fn part(line: &OwedAnswers) -> Self {
        Self { line: line.clone(), latest: Mutex::default() }
    }

    pub(super) fn feed(&self, name: &str) -> Arc<FakeSteps> {
        let stream = FakeStream::new(&self.line, name);
        *self.latest.lock().unwrap() = Arc::downgrade(&stream);
        stream
    }

    pub(super) fn publish(&self, values: impl Iterator<Item = BridgeFastValue>) {
        if let Some(stream) = self.latest.lock().unwrap().upgrade() {
            for value in values {
                stream.owe(Ok(vec![BridgeFastValueChange { key: Vec::new(), value: Some(value) }]));
            }
        }
    }

    pub(super) fn clear(&self) {
        if let Some(stream) = self.latest.lock().unwrap().upgrade() {
            stream.owe(Ok(vec![BridgeFastValueChange { key: Vec::new(), value: None }]));
        }
    }
}
