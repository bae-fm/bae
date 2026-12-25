use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};

use bae_gpui_services::commit_fields::Stored;
use futures_util::future::Shared;
use gpui::{App, AppContext, Entity, EventEmitter, Task};

use crate::write_queue::all_stored;

/// The writes a commit request has yet to wait for.
type Awaited = RefCell<Vec<Shared<Task<Stored>>>>;

/// One request to finish the active field edits of a form. Each field that takes it adds the
/// wait for its writes, and each [`WriteQueue`](crate::WriteQueue) that follows the form adds
/// its writes that have not answered, and then each write asked for while the request waits.
#[derive(Clone, Default)]
pub(crate) struct CommitRequest {
    writes: Rc<Awaited>,
}

impl CommitRequest {
    pub(crate) fn add(&self, write: Shared<Task<Stored>>) {
        self.writes.borrow_mut().push(write);
    }

    /// A handle a queue keeps to add its later writes, which does not keep the request waiting.
    pub(crate) fn downgrade(&self) -> WeakCommitRequest {
        WeakCommitRequest(Rc::downgrade(&self.writes))
    }
}

pub(crate) struct WeakCommitRequest(Weak<Awaited>);

impl WeakCommitRequest {
    /// The request, unless it has answered or nothing waits for its answer any more.
    pub(crate) fn upgrade(&self) -> Option<CommitRequest> {
        self.0.upgrade().map(|writes| CommitRequest { writes })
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

    /// Sends the text of the field with the focus, and answers once the fields' writes have
    /// answered and the following [`WriteQueue`](crate::WriteQueue)s have no unanswered write,
    /// the writes asked for while this waits included: whether core stored each, as
    /// [`CommittedTextField::drain`](crate::CommittedTextField::drain) counts a field's.
    pub fn commit_active_edits(&self, cx: &mut App) -> Task<Stored> {
        let request = CommitRequest::default();
        self.requests.update(cx, |_, cx| cx.emit(request.clone()));
        // The fields and queues take the request before this task first runs.
        cx.spawn(async move |_| {
            let mut stored = Ok(());
            // A queue adds each write asked for while this waits, so an empty list says that
            // no queue has an unanswered write.
            loop {
                let writes = std::mem::take(&mut *request.writes.borrow_mut());
                if writes.is_empty() {
                    return stored;
                }
                stored = stored.and(all_stored(writes).await);
            }
        })
    }
}
