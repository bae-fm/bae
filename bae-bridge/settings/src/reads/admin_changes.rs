//! The admin changes this device asked for, each where the app shows it, until
//! the person dismisses its outcome (§5.6).

use crate::types::{
    BridgeAdminChange, BridgeAdminChangeKind, BridgeAdminChangePlace, BridgeAdminChangeState,
    BridgeDeviceStop, BridgeMemberRole, BridgeOperationRejection,
};
use bae_bridge_shared::BridgeError;
use bae_store::{DbError, Store};
use coven::types::{FromSql, ValueRef};

// The admin changes this device asked for that show in the place `:place`
// names (`library`, `member`, with whose page in `:member`, or `members`), in
// the order this device asked for them, and whether there is one. A rename
// shows with the library's name, a role change on that person's page, and a
// removal or an approval on People and devices. Every place also lists a change
// whose operation coven lists with a kind no place shows, so that decoding it
// fails the read wherever the person looks.
coven::fragment!(
    PlaceChanges(place: &'static str, member: Option<coven::MemberId>) {
        struct AdminOperation {
            operation: i64,
            kind: String,
            outcome: Option<String>,
            member: Option<String>,
            device: hex,
            role: Option<String>,
            name: Option<String>,
            profile_name: Option<String>,
            device_name: Option<String>
        }
        changes: json<Vec<AdminOperation>>,
        place_has_change: bool,
    }
    record BridgeAdminChanges {
        changes: Vec<crate::types::BridgeAdminChange> =
            crate::reads::admin_changes::shown_changes(changes)?,
        any = place_has_change,
    },
    r#"
    WITH listed AS (
        SELECT json_group_array(json_object(
                   'operation', change.operation, 'kind', change.kind,
                   'outcome', change.outcome, 'member', change.member,
                   'device', hex(change.device), 'role', change.role, 'name', change.name,
                   'profile_name', change.profile_name, 'device_name', change.device_name)
                   ORDER BY change.operation) AS changes
        FROM @bae_members::membership::fragments::AdminOperationFacts AS change
        WHERE CASE
                  WHEN change.kind = 'RenameStore' THEN :place = 'library'
                  WHEN change.kind = 'SetRole'
                      THEN :place = 'member' AND change.member = :member
                  WHEN change.kind IN ('RemoveMember', 'RemoveDevice', 'ApproveJoin',
                                       'ReplaceMemberKeys') THEN :place = 'members'
                  ELSE 1
              END
    )
    SELECT listed.changes, json_array_length(listed.changes) > 0 AS place_has_change
    FROM listed
"#
);

coven::read!(
    PlaceAdminChanges(place: &'static str, member: Option<coven::MemberId>),
    r#"
    SELECT listed.*
    FROM @crate::reads::admin_changes::PlaceChanges(place: :place, member: :member) AS listed
"#
);

impl PlaceAdminChangesParams {
    /// The request for the changes that show in `place`, refusing a member id
    /// that does not parse.
    fn of(place: &BridgeAdminChangePlace) -> Result<Self, BridgeError> {
        let (place, member) = match place {
            BridgeAdminChangePlace::Library => ("library", None),
            BridgeAdminChangePlace::Member { member } => {
                ("member", Some(bae_bridge_shared::from_app::member(member)?))
            }
            BridgeAdminChangePlace::Members => ("members", None),
        };
        Ok(Self { place, member })
    }
}

/// The request for the admin changes that show in `place`.
pub(crate) struct AdminChangesRequest(PlaceAdminChangesParams);

impl AdminChangesRequest {
    pub(crate) fn of(place: &BridgeAdminChangePlace) -> Result<Self, BridgeError> {
        PlaceAdminChangesParams::of(place).map(Self)
    }

    /// The admin changes this device asked for that show in the place, live:
    /// each until the person acknowledges its outcome.
    pub(crate) fn subscribe(self, store: &Store) -> coven::LiveQuery<BridgeAdminChanges, DbError> {
        store.subscribe_row(self.0).process(|row| Ok(row.listed.record()?))
    }
}

/// A value the document holds as the text its column stores, decoded as the
/// column is.
fn from_text<T: FromSql>(text: &str) -> Result<T, coven::types::FromSqlError> {
    T::column_result(ValueRef::Text(text.as_bytes()))
}

pub(crate) fn shown_changes(
    changes: Vec<AdminOperation>,
) -> Result<Vec<BridgeAdminChange>, DbError> {
    changes.into_iter().map(AdminOperation::into_change).collect()
}

impl AdminOperation {
    /// The change as its place shows it.
    fn into_change(self) -> Result<BridgeAdminChange, DbError> {
        let operation = self.operation;
        let unreadable = |cause: String| {
            DbError::unreadable(format!("the admin change of operation {operation}"), cause)
        };
        let invalid = |error: coven::types::FromSqlError| unreadable(error.to_string());
        let missing = |what: &str| unreadable(what.to_owned());
        let kind: coven::OperationKind = from_text(&self.kind).map_err(invalid)?;
        let member = self.member.as_deref();
        let member = || -> Result<String, DbError> {
            let member: coven::MemberId =
                from_text(member.ok_or_else(|| missing("a member change names no member"))?)
                    .map_err(invalid)?;
            Ok(member.0.to_string())
        };
        let change = match kind {
            coven::OperationKind::RenameStore => BridgeAdminChangeKind::RenameLibrary {
                name: self.name.ok_or_else(|| missing("a rename names no name"))?,
            },
            coven::OperationKind::SetRole => BridgeAdminChangeKind::SetRole {
                member: member()?,
                member_name: self.profile_name,
                role: BridgeMemberRole::from_core(
                    from_text(
                        self.role
                            .as_deref()
                            .ok_or_else(|| missing("a role change names no role"))?,
                    )
                    .map_err(invalid)?,
                ),
            },
            coven::OperationKind::RemoveMember => BridgeAdminChangeKind::RemoveMember {
                member: member()?,
                member_name: self.profile_name,
            },
            coven::OperationKind::ApproveJoin | coven::OperationKind::ReplaceMemberKeys => {
                BridgeAdminChangeKind::Approve {
                    member: member()?,
                    member_name: self.name.or(self.profile_name),
                }
            }
            coven::OperationKind::RemoveDevice => BridgeAdminChangeKind::RemoveDevice {
                // SQLite's `hex` of NULL is empty, which is no device id.
                device: crate::reads::members::device_id(&self.device)?,
                // coven journals the removal of a device this device
                // hasn't read, which it lists only once it has.
                name: self.device_name,
            },
            other => return Err(unreadable(format!("an admin change of kind {other:?}"))),
        };
        let outcome = self
            .outcome
            .map(|stored| {
                let stored = ValueRef::Blob(stored.as_bytes());
                match kind {
                    coven::OperationKind::ReplaceMemberKeys => {
                        coven::FreshChangeOutcome::column_result(stored).map(fresh_change_outcome)
                    }
                    // RenameStore, SetRole, RemoveMember, RemoveDevice and
                    // ApproveJoin, the other kinds the match above reads.
                    _ => coven::ChangeOutcome::column_result(stored),
                }
            })
            .transpose()
            .map_err(invalid)?;
        let state = match outcome {
            None => BridgeAdminChangeState::Waiting,
            Some(coven::ChangeOutcome::Landed(_) | coven::ChangeOutcome::Satisfied) => {
                BridgeAdminChangeState::Done
            }
            Some(coven::ChangeOutcome::Rejected(reason)) => BridgeAdminChangeState::Refused {
                reason: BridgeOperationRejection::from_core(reason),
            },
            // For the second, the other devices show whether the change was made
            // before this device stopped.
            Some(
                coven::ChangeOutcome::Stopped(stop) | coven::ChangeOutcome::StoppedUnread(stop),
            ) => BridgeAdminChangeState::Stopped { stop: BridgeDeviceStop::from_core(stop) },
        };
        Ok(BridgeAdminChange { operation, change, state })
    }
}

/// How a member's key replacement ended, as an admin change ends: it is
/// never satisfied, which `ChangeOutcome` also holds.
fn fresh_change_outcome(outcome: coven::FreshChangeOutcome) -> coven::ChangeOutcome {
    match outcome {
        coven::FreshChangeOutcome::Landed(slot) => coven::ChangeOutcome::Landed(slot),
        coven::FreshChangeOutcome::Rejected(reason) => coven::ChangeOutcome::Rejected(reason),
        coven::FreshChangeOutcome::Stopped(stop) => coven::ChangeOutcome::Stopped(stop),
        coven::FreshChangeOutcome::StoppedUnread(stop) => coven::ChangeOutcome::StoppedUnread(stop),
    }
}

#[cfg(test)]
#[path = "admin_changes_tests.rs"]
mod tests;
