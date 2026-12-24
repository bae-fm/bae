use std::{cell::RefCell, rc::Rc};

use bae_gpui_services::commit_fields::Stored;
use gpui::{App, AppContext, Entity, EventEmitter, Task};

/// One request to finish the active field edits of a form. Each field that takes it adds the
/// wait for its writes, and each [`WriteQueue`](crate::WriteQueue) that follows the form adds
/// the waits for its writes that have not answered.
#[derive(Clone, Default)]
pub(crate) struct CommitRequest {
    writes: Rc<RefCell<Vec<Task<Stored>>>>,
}

impl CommitRequest {
    pub(crate) fn add(&self, write: Task<Stored>) {
        self.writes.borrow_mut().push(write);
    }
}

pub(crate) struct CommitRequests;

impl EventEmitter<CommitRequest> for CommitRequests {}

/// Commits and unfocuses the fields of one form, before its host saves or replaces the values
/// they show. Clones share the requests, which each field subscribes to.
#[derive(Clone)]
pub struct EditingCommitCommands {
    requests: Entity<CommitRequests>,
}

impl EditingCommitCommands {
    pub fn new(cx: &mut App) -> Self {
        Self { requests: cx.new(|_| CommitRequests) }
    }

    pub(crate) fn requests(&self) -> &Entity<CommitRequests> {
        &self.requests
    }

    /// Sends the text of the field with the focus, and answers once the fields' writes and the
    /// writes that the following [`WriteQueue`](crate::WriteQueue)s have not answered have:
    /// whether core stored each, as [`CommittedTextField::drain`](crate::CommittedTextField::drain)
    /// counts a field's.
    pub fn commit_active_edits(&self, cx: &mut App) -> Task<Stored> {
        let request = CommitRequest::default();
        self.requests.update(cx, |_, cx| cx.emit(request.clone()));
        // The fields and queues take the request before this task first runs.
        cx.spawn(async move |_| {
            let writes = std::mem::take(&mut *request.writes.borrow_mut());
            let mut stored = Ok(());
            for write in writes {
                stored = stored.and(write.await);
            }
            stored
        })
    }
}
