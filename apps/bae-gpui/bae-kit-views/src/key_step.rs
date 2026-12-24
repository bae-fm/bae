//! The keys that move a list's selection, each after a read that says where it goes.

use std::{future::Future, pin::Pin};

use gpui::Task;

/// A press of the Up or Down arrow key.
#[derive(Clone, Copy)]
pub struct ArrowPress {
    pub down: bool,
    /// Whether Shift extends the selection to the release it picks.
    pub extend: bool,
}

/// `read`, answering what `answer` makes of what it found: how a list whose keys run different
/// reads takes each read's answer as one type.
pub fn key_read<Found: 'static, Answer: 'static>(
    read: Task<Option<Found>>,
    answer: fn(Found) -> Answer,
) -> Pin<Box<dyn Future<Output = Option<Answer>>>> {
    Box::pin(async move { read.await.map(answer) })
}

/// A key press whose read has no answer yet. A list runs one at a time, so a held key moves as
/// fast as core answers.
pub struct KeyStep<P> {
    /// The read of where the press goes.
    _read: Task<()>,
    /// The newest press that arrived while the read ran, which runs next.
    waiting: Option<P>,
}

impl<P> KeyStep<P> {
    pub fn new(read: Task<()>) -> Self {
        Self { _read: read, waiting: None }
    }

    /// Keep `press` until the read answers, in place of any press that waited already.
    pub fn wait(&mut self, press: P) {
        self.waiting = Some(press);
    }

    /// The press that waited, as the read ends.
    pub fn into_waiting(self) -> Option<P> {
        self.waiting
    }
}
