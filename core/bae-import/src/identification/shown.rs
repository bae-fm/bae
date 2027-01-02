//! The candidates that the open panes show. Each pane changes them itself, and
//! the queue's loop reads them where it uses them. The loop takes a candidate
//! that a pane already shows first, though it has yet to take the pane's
//! command.

use super::*;

/// The candidate each open pane shows, once per pane showing it.
#[derive(Clone)]
pub(super) struct ShownCandidates(Arc<Mutex<Vec<crate::CandidateKey>>>);

impl ShownCandidates {
    /// No pane is open.
    pub(super) fn new() -> Self {
        Self(Arc::new(Mutex::new(Vec::new())))
    }

    /// The candidates the panes show now.
    pub(super) fn now(&self) -> Vec<crate::CandidateKey> {
        self.0.lock().expect("shown candidates lock poisoned").clone()
    }

    /// A pane that showed `was` shows `now`.
    fn show(&self, was: Option<&crate::CandidateKey>, now: Option<&crate::CandidateKey>) {
        let mut shown = self.0.lock().expect("shown candidates lock poisoned");
        if let Some(was) = was {
            let at = shown.iter().position(|shown| shown == was);
            shown.swap_remove(at.expect("the pane's candidate is among the shown ones"));
        }
        shown.extend(now.cloned());
    }
}

/// The candidate one pane shows. While a pane shows a candidate, the queue
/// starts that candidate ahead of every other that waits, and its runs' calls
/// are admitted ahead of every other call, those already waiting
/// included. Dropping it says the pane shows nothing.
pub struct ShownCandidate {
    candidates: ShownCandidates,
    commands: mpsc::UnboundedSender<Command>,
    /// What this pane shows.
    shown: Option<crate::CandidateKey>,
}

impl ShownCandidate {
    pub(super) fn new(
        candidates: ShownCandidates,
        commands: mpsc::UnboundedSender<Command>,
    ) -> Self {
        Self { candidates, commands, shown: None }
    }

    /// The pane shows `key` from now on, or nothing.
    pub fn show(&mut self, key: Option<crate::CandidateKey>) {
        if self.shown == key {
            return;
        }
        self.candidates.show(self.shown.as_ref(), key.as_ref());
        self.shown = key;
        // A stopped queue identifies nothing, so there is nothing to move
        // ahead.
        if self.commands.send(Command::Shown).is_err() {
            debug!("identification: the queue has stopped; the pane's candidate goes untold");
        }
    }
}

impl Drop for ShownCandidate {
    fn drop(&mut self) {
        self.show(None);
    }
}
