use bae_gpui_services::commit_fields::{FieldNotStored, Stored};

/// The text of a committed field: the stored value, the person's draft over it, and the write
/// that sends the draft. `CommittedTextField` tells it each event, and starts the task of each
/// write it returns.
#[derive(Default)]
pub(crate) struct CommittedText {
    /// The stored value that last reached the field.
    stored: String,
    /// The text the field draws in place of the stored one.
    draft: Option<Draft>,
    /// How many writes the field has made, which numbers each one.
    writes: u64,
}

struct Draft {
    /// The last text that the field and the store both had. `None` once a write replaces one that
    /// waits: core may store the replaced write's text, and the field hears no answer to it.
    agreed: Option<String>,
    stage: Stage,
}

enum Stage {
    /// The person's edit is open. `text` is what a write of it sends.
    Editing { typed: String, text: String, write: Option<TextWrite> },
    /// The edit has ended, and core has not stored its text.
    Left(TextWrite),
}

/// A write of a draft's text.
#[derive(Clone)]
pub(crate) struct TextWrite {
    pub(crate) id: u64,
    pub(crate) text: String,
    answer: Answer,
}

/// Where a write stands until core has stored its text.
#[derive(Clone, Copy, PartialEq)]
enum Answer {
    Waiting,
    Refused,
}

impl CommittedText {
    /// The text the field draws.
    pub(crate) fn shown(&self) -> &str {
        match self.draft.as_ref().map(|draft| &draft.stage) {
            Some(Stage::Editing { typed, .. }) => typed,
            Some(Stage::Left(write)) => &write.text,
            None => &self.stored,
        }
    }

    /// Whether a write waits for core's answer.
    pub(crate) fn waits(&self) -> bool {
        self.write().is_some_and(|write| write.answer == Answer::Waiting)
    }

    /// Whether core stored nothing of the last text that the field sent, or of the one it shows.
    pub(crate) fn is_refused(&self) -> bool {
        self.write().is_some_and(|write| write.answer == Answer::Refused)
    }

    /// The write of the draft's text.
    fn write(&self) -> Option<&TextWrite> {
        match &self.draft.as_ref()?.stage {
            Stage::Editing { write, .. } => write.as_ref(),
            Stage::Left(write) => Some(write),
        }
    }

    fn is_editing(&self) -> bool {
        matches!(self.draft, Some(Draft { stage: Stage::Editing { .. }, .. }))
    }

    /// Takes a stored value that reaches the field.
    pub(crate) fn take(&mut self, value: String) {
        self.stored = value;
    }

    /// Opens an edit of the drawn text, as the focus does.
    pub(crate) fn edit(&mut self) {
        if !self.is_editing() {
            let shown = self.shown().to_owned();
            self.r#type(shown.clone(), shown);
        }
    }

    /// Sets the open edit's text: `typed` is drawn, and a write sends `writing`.
    pub(crate) fn r#type(&mut self, typed: String, writing: String) {
        let (agreed, write) = match self.draft.take() {
            None => (Some(self.stored.clone()), None),
            Some(Draft { agreed, stage: Stage::Editing { write, .. } }) => (agreed, write),
            Some(Draft { agreed, stage: Stage::Left(write) }) => (agreed, Some(write)),
        };
        let stage = Stage::Editing { typed, text: writing, write };
        self.draft = Some(Draft { agreed, stage });
    }

    /// Sends the open edit's text, and returns the write if it is a new one.
    pub(crate) fn send(&mut self) -> Option<TextWrite> {
        let draft = self.draft.as_mut()?;
        let Stage::Editing { text, write, .. } = &mut draft.stage else { return None };
        match write {
            Some(last) if last.answer == Answer::Waiting => {
                if last.text == *text {
                    return None;
                }
                draft.agreed = None;
            }
            // There is nothing to write. A refused text goes on to a new write.
            _ if *text == self.stored || draft.agreed.as_ref() == Some(text) => {
                draft.agreed = Some(text.clone());
                *write = None;
                return None;
            }
            _ => {}
        }
        self.writes += 1;
        let new = TextWrite { id: self.writes, text: text.clone(), answer: Answer::Waiting };
        *write = Some(new.clone());
        Some(new)
    }

    /// [`Self::send`], except that a refused text is not sent again.
    pub(crate) fn send_unsent(&mut self) -> Option<TextWrite> {
        if let Some(Draft { stage: Stage::Editing { text, write: Some(last), .. }, .. }) =
            &self.draft
        {
            if last.text == *text {
                return None;
            }
        }
        self.send()
    }

    /// Ends the open edit and sends its text, as losing the focus does.
    pub(crate) fn leave(&mut self) -> Option<TextWrite> {
        if !self.is_editing() {
            return None;
        }
        let new = self.send();
        let write = self.write().cloned();
        self.draft = self
            .draft
            .take()
            .zip(write)
            .map(|(draft, write)| Draft { stage: Stage::Left(write), ..draft });
        new
    }

    /// [`Self::leave`] for a request to finish the edits, which also sends a refused text again.
    pub(crate) fn finish(&mut self) -> Option<TextWrite> {
        if let Some(Draft {
            stage: Stage::Left(TextWrite { answer: Answer::Refused, .. }), ..
        }) = &self.draft
        {
            self.edit();
        }
        self.leave()
    }

    /// Takes core's answer to the write numbered `id`, which changes no text once a later write
    /// has replaced it. A save returns once the app has taken the values it changed, so a stored
    /// text needs no copy here.
    pub(crate) fn answered(&mut self, id: u64, stored: Stored) {
        let Some(draft) = &mut self.draft else { return };
        let write = match &mut draft.stage {
            Stage::Editing { write: Some(write), .. } | Stage::Left(write) => write,
            Stage::Editing { write: None, .. } => return,
        };
        if write.id != id || write.answer != Answer::Waiting {
            return;
        }
        match stored {
            Err(FieldNotStored) => write.answer = Answer::Refused,
            Ok(()) => {
                draft.agreed = Some(write.text.clone());
                match &mut draft.stage {
                    Stage::Editing { write, .. } => *write = None,
                    Stage::Left(_) => self.draft = None,
                }
            }
        }
    }

    /// Drops the draft of a field that draws `saved`, so that it draws the stored value: for a
    /// value that is not read back, whose stored value stays empty.
    pub(crate) fn empty_if_still(&mut self, saved: &str) {
        if self.shown() == saved {
            self.draft = None;
        }
    }
}

#[cfg(test)]
#[path = "committed_text_tests.rs"]
mod tests;
