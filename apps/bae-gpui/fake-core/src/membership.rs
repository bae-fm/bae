use std::{
    fmt::Debug,
    sync::{Arc, Mutex, Weak},
};

use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_services::MembershipReads;
use bae_gpui_bae_kit_store::PulledValues;

use crate::keyed_readers::KeyedReaders;
use crate::session_read::SessionRead;
use crate::{FakeAddDevice, FakeAnswers, OwedAnswers, PullQueue};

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
    people: Arc<Mutex<MemberView>>,
    invitations: Mutex<Invitations>,
    admin_changes: Mutex<ReadFixtures<BridgeAdminChangePlace, BridgeAdminChanges>>,
    member_details: Mutex<ReadFixtures<String, Option<BridgeLibraryMember>>>,
    pairing: Arc<FakeAddDevice>,
    /// The error with which the next read of an invite is refused.
    invite_refusal: Mutex<Option<BridgeError>>,
    pub replies: Mutex<FakeMemberReplies>,
}

pub struct FakeMemberReplies {
    pub write: Result<(), BridgeError>,
    pub remove_device: Result<BridgeDeviceRemoval, BridgeError>,
    pub cut_off: Result<BridgeDeviceCutOff, BridgeError>,
}

impl Default for FakeMemberReplies {
    fn default() -> Self {
        Self {
            write: Ok(()),
            remove_device: Ok(BridgeDeviceRemoval { instruction: None, offers_cut_off: false }),
            cut_off: Ok(BridgeDeviceCutOff::Confirmed),
        }
    }
}

pub(super) struct MemberView {
    pub(super) current: Option<Result<BridgeMembersView, BridgeError>>,
    readers: Vec<Weak<PullQueue<BridgeMembersView>>>,
    memberships: SessionRead<BridgeMembership>,
    seeded: bool,
}

impl MemberView {
    pub(super) fn new(
        current: Option<Result<BridgeMembersView, BridgeError>>,
        membership: Result<BridgeMembership, BridgeError>,
    ) -> Self {
        Self {
            current,
            readers: Vec::new(),
            memberships: SessionRead::new(membership),
            seeded: false,
        }
    }

    pub(super) fn seed_membership(&mut self, membership: Result<BridgeMembership, BridgeError>) {
        if !self.seeded {
            self.memberships = SessionRead::new(membership);
            self.seeded = true;
        }
    }

    pub(super) fn answer_next_membership(&mut self, answer: Result<BridgeMembership, BridgeError>) {
        self.memberships.answer_next(answer);
    }

    pub(super) fn publish(&mut self, answer: Result<BridgeMembersView, BridgeError>) {
        self.readers.retain(|weak| {
            let Some(read) = weak.upgrade() else { return false };
            read.owe(answer.clone());
            true
        });
        if let Ok(view) = &answer {
            self.seeded = true;
            let membership = BridgeMembership {
                self_is_admin: view
                    .own
                    .as_ref()
                    .is_some_and(|own| own.membership.role == BridgeMemberRole::Admin),
                members: view
                    .own
                    .iter()
                    .chain(&view.others)
                    .map(|person| person.membership.clone())
                    .collect(),
            };
            if self.memberships.get().as_ref() != Ok(&membership) {
                self.memberships.publish(membership);
            }
        }
        self.current = Some(answer);
    }
}

struct ReadFixtures<K, V> {
    fixtures: FakeAnswers<K, V>,
    readers: KeyedReaders<K, V>,
}

impl<K: PartialEq + Debug + Clone, V: Clone + PartialEq + Send + 'static> ReadFixtures<K, V> {
    fn new(fixtures: FakeAnswers<K, V>) -> Self {
        Self { fixtures, readers: KeyedReaders::default() }
    }

    fn subscribe(
        &mut self,
        line: &OwedAnswers,
        name: &str,
        key: K,
        fallback: V,
    ) -> Arc<PulledValues<V>> {
        let answers = self.fixtures.get(name, &key).unwrap_or_else(|_| vec![Ok(fallback)]);
        let queue = PullQueue::with_arguments(line, name, &format!("{key:?}"));
        for answer in answers {
            queue.owe(answer);
        }
        self.readers.point(key, &queue);
        PulledValues::map(queue, std::convert::identity)
    }

    fn publish(&mut self, key: K, value: V) {
        self.fixtures.set(key.clone(), vec![Ok(value.clone())]);
        self.readers.owe(&key, value);
    }

    fn fail(&mut self, key: K, error: BridgeError) {
        self.fixtures.set(key.clone(), vec![Err(error.clone())]);
        self.readers.fail(&key, error);
    }

    fn update(&mut self, apply: impl Fn(&K, &mut V)) {
        for (key, values) in self.fixtures.entries_mut() {
            if let Some(Ok(value)) = values.last_mut() {
                let previous = value.clone();
                apply(key, value);
                if *value == previous {
                    continue;
                }
                self.readers.owe(key, value.clone());
            }
        }
    }
}

struct Invitations {
    initial: Vec<Result<Vec<BridgeInviteEntry>, BridgeError>>,
    readers: Vec<Weak<PullQueue<Vec<BridgeInviteEntry>>>>,
    invite: ReadFixtures<String, Option<BridgeInvite>>,
    waiting: ReadFixtures<Vec<String>, Option<BridgeInvite>>,
    next_id: usize,
}

impl Invitations {
    fn entries(&self) -> Result<Vec<BridgeInviteEntry>, BridgeError> {
        self.initial.last().cloned().unwrap_or_else(|| Ok(Vec::new()))
    }

    fn publish(&mut self, entries: Vec<BridgeInviteEntry>) {
        self.readers.retain(|weak| {
            let Some(read) = weak.upgrade() else { return false };
            read.owe(Ok(entries.clone()));
            true
        });
        self.initial = vec![Ok(entries)];
    }
}

impl FakeMemberSettings {
    /// `pairing` answers the reads of a pairing's status.
    pub fn new(line: OwedAnswers, reads: FakeMemberReads, pairing: Arc<FakeAddDevice>) -> Self {
        Self::for_library(
            line,
            reads,
            pairing,
            Arc::new(Mutex::new(MemberView::new(
                None,
                Ok(BridgeMembership { members: Vec::new(), self_is_admin: false }),
            ))),
        )
    }

    pub(super) fn for_library(
        line: OwedAnswers,
        reads: FakeMemberReads,
        pairing: Arc<FakeAddDevice>,
        people: Arc<Mutex<MemberView>>,
    ) -> Self {
        Self {
            line,
            pairing,
            people,
            invitations: Mutex::new(Invitations {
                initial: reads.invites,
                readers: Vec::new(),
                invite: ReadFixtures::new(reads.invite),
                waiting: ReadFixtures::new(reads.waiting_join_request),
                next_id: 1,
            }),
            admin_changes: Mutex::new(ReadFixtures::new(reads.admin_changes)),
            member_details: Mutex::new(ReadFixtures::new(reads.member)),
            invite_refusal: Mutex::default(),
            replies: Mutex::default(),
        }
    }

    pub fn subscribe_members_view(&self) -> Arc<PullQueue<BridgeMembersView>> {
        let mut people = self.people.lock().unwrap();
        let read = PullQueue::new(&self.line, "subscribe_members_view");
        if let Some(answer) = &people.current {
            read.owe(answer.clone());
        }
        people.readers.push(Arc::downgrade(&read));
        read
    }

    pub fn subscribe_members(&self) -> Arc<PulledValues<BridgeMembership>> {
        self.people.lock().unwrap().memberships.subscribe(&self.line, "subscribe_members")
    }

    /// Refuse the next read of an invite with `error` at once, after its call is recorded.
    pub fn refuse_next_invite(&self, error: BridgeError) {
        self.invite_refusal.lock().unwrap().replace(error);
    }

    pub fn publish_invites(&self, entries: Vec<BridgeInviteEntry>) {
        let mut state = self.invitations.lock().unwrap();
        for row in &entries {
            if let BridgeInviteEntry::Open { invite } = row {
                state.invite.publish(invite.id.clone(), Some(invite.clone()));
            }
        }
        state.publish(entries);
    }

    pub fn publish_invite(&self, invite: BridgeInvite) -> Result<(), BridgeError> {
        let mut state = self.invitations.lock().unwrap();
        let mut entries = state.entries()?;
        entries.retain(
            |row| !matches!(row, BridgeInviteEntry::Open { invite: open } if open.id == invite.id),
        );
        entries.push(BridgeInviteEntry::Open { invite: invite.clone() });
        state.invite.publish(invite.id.clone(), Some(invite));
        state.publish(entries);
        Ok(())
    }

    /// The invite leaves, as core's does once it expires, is declined or is
    /// cancelled: its read answers none and its row goes.
    pub fn end_invite(&self, id: &str) -> Result<(), BridgeError> {
        let mut state = self.invitations.lock().unwrap();
        let mut entries = state.entries()?;
        entries.retain(|row| !matches!(row, BridgeInviteEntry::Open { invite } if invite.id == id));
        state.invite.publish(id.to_owned(), None);
        state.waiting.update(|_, invite| clear_invite(invite, id));
        state.publish(entries);
        Ok(())
    }

    /// Fail the invite's reads with `error`: each live one, and each that starts
    /// from here on.
    pub fn fail_invite_reads(&self, id: &str, error: BridgeError) {
        let mut state = self.invitations.lock().unwrap();
        state.invite.fail(id.to_owned(), error);
    }

    pub fn publish_waiting_request(&self, mut closed: Vec<String>, invite: Option<BridgeInvite>) {
        closed.sort_unstable();
        self.invitations.lock().unwrap().waiting.publish(closed, invite);
    }

    /// The person with `id` changes, or leaves the library with none, as another device's write
    /// reaches this one.
    pub fn publish_member(&self, id: &str, member: Option<BridgeLibraryMember>) {
        self.member_details.lock().unwrap().publish(id.to_owned(), member);
    }

    pub fn publish_admin_changes(
        &self,
        place: BridgeAdminChangePlace,
        changes: BridgeAdminChanges,
    ) {
        self.admin_changes.lock().unwrap().publish(place, changes);
    }

    async fn edit_people<R>(
        &self,
        name: &str,
        args: &str,
        edit: impl FnOnce(&mut BridgeMembersView) -> Result<R, BridgeError>,
    ) -> Result<R, BridgeError> {
        self.line
            .write(name, args, || {
                self.replies.lock().unwrap().write.clone()?;
                let mut people = self.people.lock().unwrap();
                let previous = people
                    .current
                    .clone()
                    .ok_or_else(|| BridgeError::internal("The test supplied no members view"))??;
                let mut current = previous.clone();
                let result = edit(&mut current)?;
                if current != previous {
                    for person in previous.own.iter().chain(&previous.others) {
                        let id = &person.membership.id;
                        let member = member_in(&current, id);
                        if member.as_ref() != Some(person) {
                            self.member_details.lock().unwrap().publish(id.clone(), member);
                        }
                    }
                    people.publish(Ok(current));
                }
                Ok(result)
            })
            .await
    }

    pub async fn set_member_role(
        &self,
        id: String,
        role: BridgeMemberRole,
    ) -> Result<(), BridgeError> {
        self.edit_people("set_member_role", &format!("{id}, {role:?}"), |people| {
            let member =
                people.others.iter_mut().find(|row| row.membership.id == id).ok_or_else(|| {
                    BridgeError::config(format!("No fixture member with id {id}"))
                })?;
            member.membership.role = role;
            member.membership.role_change = Some(BridgeMemberRoleChange {
                role: match role {
                    BridgeMemberRole::Admin => BridgeMemberRole::Member,
                    BridgeMemberRole::Member => BridgeMemberRole::Admin,
                },
                enabled: true,
            });
            Ok(())
        })
        .await
    }

    pub async fn remove_member(&self, id: String) -> Result<(), BridgeError> {
        self.edit_people("remove_member", &id, |people| {
            if let Some(index) = people.others.iter().position(|person| person.membership.id == id)
            {
                let removed = people.others.remove(index);
                people.members -= 1;
                people.devices -= u64::from(removed.membership.active_device_count);
            }
            Ok(())
        })
        .await
    }

    pub async fn remove_device(&self, device: u64) -> Result<BridgeDeviceRemoval, BridgeError> {
        self.edit_people("remove_device", &device.to_string(), |people| {
            let answer = self.replies.lock().unwrap().remove_device.clone()?;
            for person in people.own.iter_mut().chain(&mut people.others) {
                let member = &mut person.membership;
                if let Some(index) = member.active_devices.iter().position(|row| row.id == device) {
                    member.active_devices.remove(index);
                    member.active_device_count -= 1;
                    people.devices -= 1;
                    break;
                }
            }
            Ok(answer)
        })
        .await
    }

    pub async fn confirm_device_cut_off(
        &self,
        device: u64,
    ) -> Result<BridgeDeviceCutOff, BridgeError> {
        self.line
            .write("confirm_device_cut_off", &device.to_string(), || {
                self.replies.lock().unwrap().cut_off.clone()
            })
            .await
    }

    pub async fn rename_profile(&self, name: String) -> Result<(), BridgeError> {
        self.edit_profile("rename_profile", &name, |profile| profile.name = name.clone()).await
    }

    pub async fn set_avatar(&self, bytes: Option<Vec<u8>>) -> Result<(), BridgeError> {
        self.edit_profile(
            "set_avatar",
            if bytes.is_some() { "picture" } else { "none" },
            |profile| {
                profile.avatar_version = bytes.as_ref().map(|_| {
                    format!("{}-next", profile.avatar_version.as_deref().unwrap_or("avatar"))
                });
            },
        )
        .await
    }

    pub async fn set_history_sharing(
        &self,
        sharing: BridgeHistorySharing,
    ) -> Result<(), BridgeError> {
        self.edit_profile("set_history_sharing", &format!("{sharing:?}"), |profile| {
            profile.history_sharing = sharing;
        })
        .await
    }

    async fn edit_profile(
        &self,
        name: &str,
        args: &str,
        edit: impl FnOnce(&mut BridgeProfile),
    ) -> Result<(), BridgeError> {
        self.edit_people(name, args, |view| {
            let profile =
                view.own.as_mut().and_then(|own| own.profile.as_mut()).ok_or_else(|| {
                    BridgeError::internal("The fixture needs a profile for this person")
                })?;
            edit(profile);
            Ok(())
        })
        .await
    }

    pub async fn invite_member(
        &self,
        role: BridgeMemberRole,
        access: BridgeInviteAccess,
        lifetime: BridgeInviteLifetime,
    ) -> Result<String, BridgeError> {
        let (description, access, label) = match access {
            BridgeInviteAccess::ProviderAccount { email } => (
                format!("account {email}"),
                BridgeMemberAccess::ProviderAccount { email: email.clone() },
                email,
            ),
            BridgeInviteAccess::S3AccessKey { access_key_id, .. } => (
                format!("key {access_key_id}"),
                BridgeMemberAccess::S3AccessKey { access_key_id: access_key_id.clone() },
                access_key_id,
            ),
            BridgeInviteAccess::HeldS3AccessKey => (
                "held key".into(),
                BridgeMemberAccess::S3AccessKey { access_key_id: "held-key".into() },
                "held-key".into(),
            ),
        };
        self.line
            .write("invite_member", &format!("{role:?}, {description}, {lifetime:?}"), || {
                self.replies.lock().unwrap().write.clone()?;
                let mut state = self.invitations.lock().unwrap();
                let mut entries = state.entries()?;
                let id = format!("invite-{}", state.next_id);
                state.next_id += 1;
                let invite = BridgeInvite {
                    id: id.clone(),
                    member: format!("invitee-{id}"),
                    label_initials: label.chars().take(1).collect(),
                    label,
                    access,
                    shown: BridgeInviteShown::Granting,
                    held: None,
                };
                entries.push(BridgeInviteEntry::Open { invite: invite.clone() });
                state.invite.publish(id.clone(), Some(invite));
                state.publish(entries);
                Ok(id)
            })
            .await
    }

    pub async fn cancel_invite(&self, id: String) -> Result<(), BridgeError> {
        self.line
            .write("cancel_invite", &id, || {
                self.replies.lock().unwrap().write.clone()?;
                self.end_invite(&id)
            })
            .await
    }

    pub async fn dismiss_refused_invite(&self, operation: i64) -> Result<(), BridgeError> {
        self.line.write("dismiss_refused_invite", &operation.to_string(), || {
            self.replies.lock().unwrap().write.clone()?;
            let mut state = self.invitations.lock().unwrap();
            let mut entries = state.entries()?;
            entries.retain(|row| !matches!(row, BridgeInviteEntry::Refused { refused } if refused.operation == operation));
            state.publish(entries);
            Ok(())
        }).await
    }

    pub async fn approve_join_request(
        &self,
        request: Arc<BridgeJoinRequest>,
    ) -> Result<(), BridgeError> {
        self.decide_join("approve_join_request", &request.info().invite).await
    }

    pub async fn decline_join_request(
        &self,
        request: Arc<BridgeJoinRequest>,
    ) -> Result<(), BridgeError> {
        self.decide_join("decline_join_request", &request.info().invite).await
    }

    pub(super) async fn decide_join(&self, command: &str, id: &str) -> Result<(), BridgeError> {
        self.line
            .write(command, id, || {
                self.replies.lock().unwrap().write.clone()?;
                self.invitations
                    .lock()
                    .unwrap()
                    .waiting
                    .update(|_, invite| clear_invite(invite, id));
                Ok(())
            })
            .await
    }

    pub async fn acknowledge_admin_change(&self, operation: i64) -> Result<(), BridgeError> {
        self.line
            .write("acknowledge_admin_change", &operation.to_string(), || {
                self.replies.lock().unwrap().write.clone()?;
                self.admin_changes.lock().unwrap().update(|_, changes| {
                    changes.changes.retain(|row| row.operation != operation);
                    changes.any = !changes.changes.is_empty();
                });
                Ok(())
            })
            .await
    }
}

fn clear_invite(invite: &mut Option<BridgeInvite>, id: &str) {
    if invite.as_ref().is_some_and(|invite| invite.id == id) {
        *invite = None;
    }
}

fn member_in(people: &BridgeMembersView, id: &str) -> Option<BridgeLibraryMember> {
    people.own.iter().chain(&people.others).find(|row| row.membership.id == id).cloned()
}

impl MembershipReads for FakeMemberSettings {
    type InviteHold = FakeInviteScreenSync;

    fn members(&self) -> Arc<PulledValues<BridgeMembership>> {
        self.subscribe_members()
    }

    fn people(&self) -> Arc<PulledValues<BridgeMembersView>> {
        PulledValues::map(self.subscribe_members_view(), std::convert::identity)
    }

    fn follow_add_device(
        &self,
        pairing: String,
    ) -> Result<Arc<PulledValues<BridgeAddDeviceStatus>>, BridgeError> {
        self.pairing.follow_add_device(pairing)
    }

    fn invites(&self) -> Arc<PulledValues<Vec<BridgeInviteEntry>>> {
        let mut state = self.invitations.lock().unwrap();
        let queue = PullQueue::new(&self.line, "subscribe_invites");
        if state.initial.is_empty() {
            queue.owe(Ok(Vec::new()));
        }
        for answer in &state.initial {
            queue.owe(answer.clone());
        }
        state.readers.push(Arc::downgrade(&queue));
        PulledValues::map(queue, std::convert::identity)
    }

    fn invite(&self, id: String) -> Result<Arc<PulledValues<Option<BridgeInvite>>>, BridgeError> {
        let read = self.invitations.lock().unwrap().invite.subscribe(
            &self.line,
            "subscribe_invite",
            id,
            None,
        );
        match self.invite_refusal.lock().unwrap().take() {
            Some(error) => Err(error),
            None => Ok(read),
        }
    }

    fn waiting_join_request(
        &self,
        mut closed: Vec<String>,
    ) -> Result<Arc<PulledValues<Option<BridgeInvite>>>, BridgeError> {
        closed.sort_unstable();
        Ok(self.invitations.lock().unwrap().waiting.subscribe(
            &self.line,
            "subscribe_waiting_join_request",
            closed,
            None,
        ))
    }

    fn member(
        &self,
        id: String,
    ) -> Result<Arc<PulledValues<Option<BridgeLibraryMember>>>, BridgeError> {
        let people = self.people.lock().unwrap();
        let fallback = people
            .current
            .as_ref()
            .and_then(|answer| answer.as_ref().ok())
            .and_then(|view| member_in(view, &id));
        Ok(self.member_details.lock().unwrap().subscribe(
            &self.line,
            "subscribe_member",
            id,
            fallback,
        ))
    }

    fn admin_changes(
        &self,
        place: BridgeAdminChangePlace,
    ) -> Result<Arc<PulledValues<BridgeAdminChanges>>, BridgeError> {
        Ok(self.admin_changes.lock().unwrap().subscribe(
            &self.line,
            "subscribe_admin_changes",
            place,
            BridgeAdminChanges { changes: Vec::new(), any: false },
        ))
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
