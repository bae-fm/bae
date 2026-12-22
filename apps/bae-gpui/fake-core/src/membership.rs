use std::{fmt::Debug, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeAdminChangePlace, BridgeAdminChanges, BridgeError, BridgeInvite, BridgeInviteEntry,
    BridgeLibraryMember,
};
use bae_gpui_bae_kit_services::MembershipReads;
use bae_gpui_bae_kit_store::PulledValues;

use crate::{FakeAnswers, OwedAnswers, PullQueue};

#[derive(Default)]
pub struct FakeMemberReads {
    pub invites: Vec<Result<Vec<BridgeInviteEntry>, BridgeError>>,
    pub member: FakeAnswers<String, Option<BridgeLibraryMember>>,
    pub invite: FakeAnswers<String, Option<BridgeInvite>>,
    pub waiting_join_request: FakeAnswers<Vec<String>, Option<BridgeInvite>>,
    pub admin_changes: FakeAnswers<BridgeAdminChangePlace, BridgeAdminChanges>,
}

pub struct FakeMemberSettings {
    line: OwedAnswers,
    reads: FakeMemberReads,
}

impl FakeMemberSettings {
    pub fn new(line: OwedAnswers, reads: FakeMemberReads) -> Self {
        Self { line, reads }
    }

    fn fixed<K: Debug + PartialEq, V: Send + Clone + 'static>(
        &self,
        name: &str,
        key: K,
        fixture: &FakeAnswers<K, V>,
    ) -> Result<Arc<PulledValues<V>>, BridgeError> {
        let answers = fixture.get(name, &key)?;
        let queue = PullQueue::with_arguments(&self.line, name, &format!("{key:?}"));
        for answer in answers {
            queue.owe(answer);
        }
        Ok(PulledValues::map(queue, std::convert::identity))
    }
}

impl MembershipReads for FakeMemberSettings {
    type InviteHold = FakeInviteScreenSync;

    fn invites(&self) -> Arc<PulledValues<Vec<BridgeInviteEntry>>> {
        let queue = PullQueue::new(&self.line, "subscribe_invites");
        for answer in &self.reads.invites {
            queue.owe(answer.clone());
        }
        PulledValues::map(queue, std::convert::identity)
    }

    fn invite(&self, id: String) -> Result<Arc<PulledValues<Option<BridgeInvite>>>, BridgeError> {
        self.fixed("subscribe_invite", id, &self.reads.invite)
    }

    fn waiting_join_request(
        &self,
        mut closed: Vec<String>,
    ) -> Result<Arc<PulledValues<Option<BridgeInvite>>>, BridgeError> {
        closed.sort_unstable();
        self.fixed("subscribe_waiting_join_request", closed, &self.reads.waiting_join_request)
    }

    fn member(
        &self,
        id: String,
    ) -> Result<Arc<PulledValues<Option<BridgeLibraryMember>>>, BridgeError> {
        self.fixed("subscribe_member", id, &self.reads.member)
    }

    fn admin_changes(
        &self,
        place: BridgeAdminChangePlace,
    ) -> Result<Arc<PulledValues<BridgeAdminChanges>>, BridgeError> {
        self.fixed("subscribe_admin_changes", place, &self.reads.admin_changes)
    }

    fn hold_invite_screen_sync(&self) -> Self::InviteHold {
        self.line.record_infallible("hold_invite_screen_sync");
        FakeInviteScreenSync(self.line.clone())
    }
}

pub struct FakeInviteScreenSync(OwedAnswers);

impl Drop for FakeInviteScreenSync {
    fn drop(&mut self) {
        self.0.record_infallible("release_invite_screen_sync");
    }
}
