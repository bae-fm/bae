//! People's open invites and the invites a provider's refusal to share ended,
//! the invite a sheet shows, and the join request waiting for a decision.

use crate::types::{
    BridgeInvite, BridgeInviteEntry, BridgeInviteProgress, BridgeInviteShown, BridgeMemberAccess,
    BridgeMemberRole, BridgeRefusedInvite,
};
use bae_bridge_shared::BridgeSharingRefusal;
use bae_members::membership::{InviteProgress, InviteShown};
use bae_store::{DbError, Store};
use coven::types::{FromSql, ValueRef};
use std::sync::Arc;

// An open invite as People and its sheet show it. It waits for this device's
// storage while its access is not granted, coven holds no pending record
// against it and this device is offline.
coven::fragment!(
    ShownInvite {
        invite_id: sql,
        stage: sql,
        has_request: sql,
        requester: Option<String>,
        record: Option<Vec<u8>>,
        cause: Option<String>,
        waits_for_storage: bool,
    },
    r#"
    SELECT open.operation, open.invite, open.invite_id, open.stage, open.has_request,
           open.requester, open.record, open.cause,
           open.stage = 'granting' AND open.record IS NULL AND current.offline
               AS waits_for_storage
    FROM @bae_members::membership::fragments::OpenInvite AS open
    JOIN @bae_sync_status::sync_status::fragments::CurrentSyncStatus AS current
"#
);

// Every row of People's invites in the order coven started their operations:
// this device's open invites, each with its columns, and each invite whose
// operation ended with a sharing refusal nobody has dismissed, with how it
// ended.
coven::read!(
    ListedInvites { listed_operation: i64, outcome: Option<coven::InviteOutcome> },
    r#"
    SELECT listed.listed_operation, listed.outcome, open.*
    FROM @bae_members::membership::fragments::InviteOperations AS listed
    LEFT JOIN @crate::reads::invites::ShownInvite AS open
           ON open.operation = listed.listed_operation
    ORDER BY listed.listed_operation
"#
);

// The open invite whose id, as canonical UUID text, is `:invite`, while it is
// open.
coven::read!(
    InviteOfId(invite: String),
    r#"
    SELECT open.*
    FROM @crate::reads::invites::ShownInvite AS open
    WHERE open.invite_id = :invite
"#
);

// The first open invite, in the order coven started their operations, whose
// join request waits for the admin's decision, leaving out the invites whose
// ids the JSON array `:closed` holds.
coven::read!(
    FirstWaitingRequest(closed: String),
    r#"
    SELECT open.*
    FROM @crate::reads::invites::ShownInvite AS open
    WHERE open.stage = 'waiting' AND open.has_request
      AND open.invite_id NOT IN (SELECT closed.value FROM json_each(:closed) AS closed)
    ORDER BY open.operation
    LIMIT 1
"#
);

/// This device's open invites, each with the pending record of its operation
/// when coven holds one that is a hold, and the invites a sharing refusal ended
/// and nobody dismissed, live, in the order coven started their operations.
pub(crate) fn subscribe_invites(
    store: &Store,
) -> coven::LiveQuery<Vec<BridgeInviteEntry>, DbError> {
    store
        .subscribe(ListedInvitesParams {})
        .process(|rows| rows.into_iter().map(invite_entry).collect())
}

/// The open invite `invite`, live: none once it has ended, by approval,
/// decline, cancel or expiry, or a sharing refusal.
pub(crate) fn subscribe_invite(
    store: &Store,
    invite: coven::InviteId,
) -> coven::LiveQuery<Option<BridgeInvite>, DbError> {
    let invite = invite.0.to_string();
    store
        .subscribe_optional(InviteOfIdParams { invite })
        .process(|row| row.map(|row| row.open.into_invite()).transpose())
}

/// The first of this device's open invites, in the order coven started their
/// operations, whose join request waits for the admin's decision, leaving out
/// the invites in `closed`: the ones whose request the person closed. None
/// while no other request waits.
pub(crate) fn subscribe_waiting_request(
    store: &Store,
    closed: Vec<coven::InviteId>,
) -> coven::LiveQuery<Option<BridgeInvite>, DbError> {
    let closed = serde_json::Value::from(
        closed.iter().map(|invite| invite.0.to_string()).collect::<Vec<_>>(),
    )
    .to_string();
    store
        .subscribe_optional(FirstWaitingRequestParams { closed })
        .process(|row| row.map(|row| row.open.into_invite()).transpose())
}

/// The entry one row of [`ListedInvites`] lists.
fn invite_entry(row: ListedInvitesRow) -> Result<BridgeInviteEntry, DbError> {
    match (row.open, row.outcome) {
        (Some(open), None) => Ok(BridgeInviteEntry::Open { invite: open.into_invite()? }),
        (None, Some(coven::InviteOutcome::SharingRefused { account, refusal })) => {
            let refusal = BridgeSharingRefusal::from_core(refusal);
            Ok(BridgeInviteEntry::Refused {
                refused: BridgeRefusedInvite {
                    operation: row.listed_operation,
                    address_initials: bae_members::profiles::initials(&account),
                    address: account,
                    reason_key: refusal.loc_key().to_string(),
                    refusal,
                },
            })
        }
        (open, outcome) => Err(DbError::unreadable(
            format!("the invite of operation {}", row.listed_operation),
            (open.is_some(), outcome),
        )),
    }
}

/// What names an invite: the address it shares with, or on S3 the id of the
/// key it carries. Nothing does for a library that a computer or bae cloud
/// keeps.
fn invite_label(access: &coven::MemberAccess) -> Option<String> {
    match access {
        coven::MemberAccess::ProviderAccount(address) => Some(address.clone()),
        coven::MemberAccess::S3AccessKey { access_key_id } => Some(access_key_id.clone()),
        coven::MemberAccess::KeepingComputer { .. } | coven::MemberAccess::StorageService => None,
    }
}

impl ShownInvite {
    /// The invite these columns hold.
    fn into_invite(self) -> Result<BridgeInvite, DbError> {
        let operation = coven::OperationId(self.operation);
        let unreadable = |cause: String| {
            DbError::unreadable(format!("the invite of operation {}", operation.0), cause)
        };
        let invite = coven::Invite::from_columns(&self.invite, operation)
            .map_err(|error| unreadable(error.to_string()))?;
        let held = self
            .record
            .map(|record| {
                let mut record = coven::PendingRecord::column_result(ValueRef::Blob(&record))
                    .map_err(|error| unreadable(error.to_string()))?;
                record.cause = self.cause;
                Ok::<_, DbError>(bae_sync_status::PendingWait::of(&record))
            })
            .transpose()?;
        // A recovering member's request carries no name; a member with no
        // profile is a row no writer here makes.
        let requester = self.requester;
        let named = || {
            requester.clone().ok_or_else(|| {
                unreadable("the member recovering with it has no name in people".to_string())
            })
        };
        let label = invite_label(&invite.access);
        let shown = match bae_members::membership::invite_shown(&invite) {
            InviteShown::Granting if self.waits_for_storage => BridgeInviteShown::WaitingForStorage,
            InviteShown::Granting => BridgeInviteShown::Granting,
            InviteShown::Code { code, progress } => BridgeInviteShown::Code {
                code,
                progress: match progress {
                    InviteProgress::Waiting => BridgeInviteProgress::Waiting,
                    InviteProgress::Deciding(request) => BridgeInviteProgress::Deciding {
                        request: Arc::new(crate::BridgeJoinRequest::new(request, named()?)),
                    },
                    InviteProgress::Joining => {
                        let name = named()?;
                        BridgeInviteProgress::Joining {
                            initials: bae_members::profiles::initials(&name),
                            name,
                        }
                    }
                },
            },
        };
        Ok(BridgeInvite {
            id: invite.id.0.to_string(),
            member: invite.member.0.to_string(),
            label_initials: label.as_deref().map(bae_members::profiles::initials),
            label,
            role: match invite.admits {
                coven::Invitee::NewPerson { role } => Some(BridgeMemberRole::from_core(role)),
                coven::Invitee::MemberKeys => None,
            },
            made_at: invite.made_at,
            ends_at: invite.expires_at,
            access: BridgeMemberAccess::from_core(invite.access),
            shown,
            held: held.map(bae_bridge_shared::BridgePendingWait::from_core),
        })
    }
}

#[cfg(test)]
#[path = "invites_tests.rs"]
mod tests;
