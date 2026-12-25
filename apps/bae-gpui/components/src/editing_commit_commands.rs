use bae_gpui_services::{
    commit_fields::Stored,
    serial_commands::{CommitRequest, SerialCommands},
};
use gpui::{App, AppContext, Context, Entity, EventEmitter, Task};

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

    /// Has each request of these commands also wait until `writes` has no unanswered write, for
    /// the requests that arrive while the view that follows lives.
    pub fn follow<T: 'static>(&self, writes: &SerialCommands, cx: &mut Context<T>) {
        let writes = writes.clone();
        cx.subscribe(&self.requests, move |_, _, request, _| writes.join(request)).detach();
    }

    /// Sends the text of the field with the focus, and answers once the fields' writes have
    /// answered and the followed [`SerialCommands`] have no unanswered write,
    /// the writes asked for while this waits included: whether core stored each, as
    /// [`CommittedTextField::drain`](crate::CommittedTextField::drain) counts a field's.
    pub fn commit_active_edits(&self, cx: &mut App) -> Task<Stored> {
        let request = self.ask(CommitRequest::default(), cx);
        cx.spawn(async move |_| request.answered().await)
    }

    /// Does what [`Self::commit_active_edits`] does for the fields alone, not for the followed
    /// [`SerialCommands`]: for a command that waits for the writes it follows itself. The request
    /// it answers has the writes that the fields wait on once the caller's update ends.
    pub fn send_active_texts(&self, cx: &mut App) -> CommitRequest {
        self.ask(CommitRequest::for_texts(), cx)
    }

    /// Has the fields and followed commands take `request` once the caller's update ends, before
    /// a task that the caller spawns first runs.
    fn ask(&self, request: CommitRequest, cx: &mut App) -> CommitRequest {
        self.requests.update(cx, |_, cx| cx.emit(request.clone()));
        request
    }
}
