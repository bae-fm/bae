//! The admin changes this device asked for (§5.6): what each changes, in
//! `admin_operations`, written in the write that journals the change, and
//! how coven's `coven_operations` lists its operation. The write that
//! acknowledges a change's outcome deletes its row.

use super::members::device_id;
use super::*;
use crate::admin_change::{
    AdminChange, AdminChangeDismissError, AdminChangeKind, AdminChangePlace, AdminChangeState,
    AdminChanges,
};
use bae_store::WriteStatements;
use rusqlite::types::{FromSql, FromSqlError, ValueRef};

/// What an admin change changes, as its `admin_operations` row holds it.
pub(super) enum AdminTarget {
    LibraryName(String),
    Role(coven::MemberId, coven::MemberRole),
    Member(coven::MemberId),
    Device(coven::DeviceId),
    /// The member a request joins as, and the name their request carried;
    /// none for a recovery, whose profile already has one.
    Approval(coven::MemberId, Option<String>),
}

// The admin changes this device asked for that show in the place `:place`
// names (`library`, `member`, with whose page in `:member`, or `members`), in
// the order this device asked for them, each with its operation as coven lists
// it, the person's profile name and the device's name. `coven_operations`
// lists a change's operation until the write that deletes the change's row
// acknowledges it. Every place also lists a change whose operation coven lists
// with a kind no place shows, so that decoding it fails the read wherever the
// person looks.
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
        changes: json<Vec<AdminOperation>>
    },
    r#"
    SELECT json_group_array(json_object(
               'operation', a.operation, 'kind', o.kind,
               'outcome', CAST(o.outcome AS TEXT), 'member', a.member, 'device', hex(a.device),
               'role', a.role, 'name', a.name, 'profile_name', profile.name,
               'device_name', d.name)
               ORDER BY a.operation) AS changes
    FROM admin_operations AS a
    JOIN coven_operations AS o ON o.operation = a.operation
    LEFT JOIN @crate::profiles::fragments::ProfileRow AS profile ON profile.id = a.member
    LEFT JOIN coven_devices AS d ON d.device = a.device
    WHERE CASE
              WHEN o.kind = 'RenameStore' THEN :place = 'library'
              WHEN o.kind = 'SetRole' THEN :place = 'member' AND a.member = :member
              WHEN o.kind IN ('RemoveMember', 'RemoveDevice', 'ApproveJoin',
                              'ReplaceMemberKeys') THEN :place = 'members'
              ELSE 1
          END
"#
);

// A place's admin changes, and whether it has one.
coven::read!(
    writer PlaceAdminChanges(place: &'static str, member: Option<coven::MemberId>) {
        place_has_change: bool
    },
    r#"
    SELECT listed.*, json_array_length(listed.changes) > 0 AS place_has_change
    FROM @crate::membership::admin_operations::PlaceChanges(
             place: :place, member: :member) AS listed
"#
);

impl PlaceAdminChangesParams {
    /// The request for the changes that show in `place`.
    pub(crate) fn of(place: &AdminChangePlace) -> Self {
        let (place, member) = match place {
            AdminChangePlace::Library => ("library", None),
            AdminChangePlace::Member(member) => ("member", Some(*member)),
            AdminChangePlace::Members => ("members", None),
        };
        Self { place, member }
    }
}

/// The admin changes of a place as its read returns them.
fn admin_changes_of(row: PlaceAdminChangesRow) -> Result<AdminChanges, DbError> {
    let changes = row
        .listed
        .changes
        .into_iter()
        .map(AdminOperation::into_change)
        .collect::<Result<_, _>>()?;
    Ok(AdminChanges { changes, any: row.place_has_change })
}

/// A value the document holds as the text its column stores, decoded as the
/// column is.
fn from_text<T: FromSql>(text: &str) -> Result<T, FromSqlError> {
    T::column_result(ValueRef::Text(text.as_bytes()))
}

impl AdminOperation {
    /// The change as its place shows it.
    fn into_change(self) -> Result<AdminChange, DbError> {
        let operation = coven::OperationId(self.operation);
        let unreadable = |cause: String| {
            DbError::unreadable(format!("the admin change of operation {}", operation.0), cause)
        };
        let invalid = |error: FromSqlError| unreadable(error.to_string());
        let missing = |what: &str| unreadable(what.to_owned());
        let kind: coven::OperationKind = from_text(&self.kind).map_err(invalid)?;
        let member = self.member.as_deref();
        let member = || -> Result<coven::MemberId, DbError> {
            from_text(member.ok_or_else(|| missing("a member change names no member"))?)
                .map_err(invalid)
        };
        let change = match kind {
            coven::OperationKind::RenameStore => AdminChangeKind::RenameLibrary {
                name: self.name.ok_or_else(|| missing("a rename names no name"))?,
            },
            coven::OperationKind::SetRole => AdminChangeKind::SetRole {
                member: member()?,
                member_name: self.profile_name,
                role: from_text(
                    self.role.as_deref().ok_or_else(|| missing("a role change names no role"))?,
                )
                .map_err(invalid)?,
            },
            coven::OperationKind::RemoveMember => {
                AdminChangeKind::RemoveMember { member: member()?, member_name: self.profile_name }
            }
            coven::OperationKind::ApproveJoin | coven::OperationKind::ReplaceMemberKeys => {
                AdminChangeKind::Approve {
                    member: member()?,
                    member_name: self.name.or(self.profile_name),
                }
            }
            coven::OperationKind::RemoveDevice => AdminChangeKind::RemoveDevice {
                // SQLite's `hex` of NULL is empty, which is no device id.
                device: device_id(&self.device)?,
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
            None => AdminChangeState::Waiting,
            Some(coven::ChangeOutcome::Landed(_) | coven::ChangeOutcome::Satisfied) => {
                AdminChangeState::Done
            }
            Some(coven::ChangeOutcome::Rejected(reason)) => AdminChangeState::Refused(reason),
            Some(coven::ChangeOutcome::Stopped(stop)) => AdminChangeState::Stopped(stop),
        };
        Ok(AdminChange { operation, change, state })
    }
}

/// How a member's key replacement ended, as an admin change ends: it is
/// never satisfied, which `ChangeOutcome` also holds.
fn fresh_change_outcome(outcome: coven::FreshChangeOutcome) -> coven::ChangeOutcome {
    match outcome {
        coven::FreshChangeOutcome::Landed(slot) => coven::ChangeOutcome::Landed(slot),
        coven::FreshChangeOutcome::Rejected(reason) => coven::ChangeOutcome::Rejected(reason),
        coven::FreshChangeOutcome::Stopped(stop) => coven::ChangeOutcome::Stopped(stop),
    }
}

coven::write!(
    InsertAdminOperation(
        operation: i64,
        member: Option<coven::MemberId>,
        device: Option<coven::DeviceId>,
        role: Option<coven::MemberRole>,
        name: Option<&'p str>,
    ),
    r#"
    INSERT INTO admin_operations (operation, member, device, role, name)
    VALUES (:operation, :member, :device, :role, :name)
"#
);

coven::write!(
    DeleteAdminOperation(operation: i64),
    r#"DELETE FROM admin_operations WHERE operation = :operation"#
);

/// Record what the change journaled as `operation` changes, in its write.
pub(super) fn insert_admin_operation(
    sql: &WriteContext<'_>,
    operation: coven::OperationId,
    target: &AdminTarget,
) -> rusqlite::Result<()> {
    let (member, device, role, name) = match target {
        AdminTarget::LibraryName(name) => (None, None, None, Some(name.as_str())),
        AdminTarget::Role(member, role) => (Some(*member), None, Some(*role), None),
        AdminTarget::Member(member) => (Some(*member), None, None, None),
        AdminTarget::Device(device) => (None, Some(*device), None, None),
        AdminTarget::Approval(member, invitee) => (Some(*member), None, None, invitee.as_deref()),
    };
    sql.run(&InsertAdminOperationParams { operation: operation.0, member, device, role, name })?;
    Ok(())
}

impl Membership {
    /// Make an admin change in a write of its own: `change` runs coven's step
    /// and the write records what it changes, when it journals an operation
    /// (none when the library already has it), so the change and its row
    /// commit together.
    pub(super) async fn admin_change<R: Send + 'static>(
        &self,
        target: AdminTarget,
        change: impl FnOnce(&WriteContext<'_>) -> Result<(Option<coven::OperationId>, R), coven::SyncError>
            + Send
            + 'static,
    ) -> Result<R, coven::SyncError> {
        self.store
            .write(move |sql| {
                let (operation, value) = change(&sql)?;
                if let Some(operation) = operation {
                    insert_admin_operation(&sql, operation, &target)?;
                }
                Ok(value)
            })
            .await
    }

    /// The admin changes this device asked for that show in `place`, live:
    /// each until the person acknowledges its outcome.
    pub fn subscribe_admin_changes(
        &self,
        place: AdminChangePlace,
    ) -> coven::LiveQuery<AdminChanges, bae_store::DbError> {
        self.store.subscribe_row(PlaceAdminChangesParams::of(&place)).process(admin_changes_of)
    }

    /// Acknowledge a finished admin change's outcome, so it leaves the list:
    /// coven's operation and its row go in one write. One still running is
    /// refused with coven's `OperationRunning`, and an operation that is no
    /// admin change of this device's as `NotAdminChange`.
    pub async fn acknowledge_admin_change(
        &self,
        operation: coven::OperationId,
    ) -> Result<(), AdminChangeDismissError> {
        let acknowledged = self
            .store
            .call(move |sql| {
                let deleted = sql.run(&DeleteAdminOperationParams { operation: operation.0 })?;
                if deleted == 0 {
                    return Ok(false);
                }
                sql.acknowledge_operation(operation)?;
                Ok(true)
            })
            .await?;
        match acknowledged {
            true => Ok(()),
            false => Err(AdminChangeDismissError::NotAdminChange(operation)),
        }
    }
}

/// Why the person's dismissal of an invite a sharing refusal ended was
/// refused.
#[derive(Debug, thiserror::Error)]
pub enum RefusedInviteDismissError {
    /// The operation is no invite's that a refused sharing ended, or one
    /// dismissed already. Nothing was acknowledged.
    #[error("operation {0:?} is no invite a sharing refusal ended")]
    NotRefusedInvite(coven::OperationId),
    #[error(transparent)]
    Database(#[from] bae_store::DbError),
}

/// A bug the store's write carried back, which the store reported as it
/// returned; a refusal holds none.
impl bae_util::task_failure::ReportedBug for RefusedInviteDismissError {
    fn reported_bug(&self) -> Option<&coven::task::Bug> {
        match self {
            Self::Database(error) => error.reported_bug(),
            Self::NotRefusedInvite(_) => None,
        }
    }
}

/// Why an invite couldn't be made.
#[derive(Debug, thiserror::Error)]
pub enum InviteError {
    /// This device's person has no name: no profile, no request for one and
    /// no name kept from creating the library. No path makes such a person,
    /// so this is a bug of bae's.
    #[error("the inviting person has no name")]
    InviterUnnamed,
    #[error(transparent)]
    Database(#[from] bae_store::DbError),
    #[error(transparent)]
    Sync(#[from] coven::SyncError),
}

impl Membership {
    /// Invite a new person, in the role and for the lifetime chosen, with the
    /// access chosen.
    /// The invite names its inviter by the name this person goes by, which
    /// the joining person's screens show; it carries no name for the invited
    /// person, who types theirs (§5.4, §5.6).
    pub async fn invite_member(
        &self,
        role: coven::MemberRole,
        access: coven::InviteAccess,
        lifetime: coven::InviteLifetime,
    ) -> Result<coven::InviteId, InviteError> {
        let inviter = self
            .store
            .read(|sql| crate::profiles::name_this_member_goes_by(&sql))
            .await?
            .ok_or(InviteError::InviterUnnamed)?;
        Ok(self.store.invite_member(role, access, lifetime, inviter).await?)
    }
}

// Whether `coven_operations` lists the invite `operation`, which it does only
// once a sharing refusal ended it.
coven::read!(
    writer RefusedInvite(operation: i64) { refused: bool },
    r#"
    SELECT EXISTS (SELECT 1 FROM coven_operations AS invite
                   WHERE invite.operation = :operation AND invite.kind = 'Invite') AS refused
"#
);

impl Membership {
    /// Dismiss an invite a sharing refusal ended: coven's operation outcome
    /// is acknowledged, so the notice leaves the list in that write.
    /// `coven_operations` lists an invite only once a sharing refusal ends
    /// it, so any other operation is refused with `NotRefusedInvite`, as is
    /// one dismissed already.
    pub async fn dismiss_refused_invite(
        &self,
        operation: coven::OperationId,
    ) -> Result<(), RefusedInviteDismissError> {
        let acknowledged = self
            .store
            .call(move |sql| {
                let refused =
                    bae_store::statement_row(sql, &RefusedInviteParams { operation: operation.0 })?
                        .refused;
                if refused {
                    sql.acknowledge_operation(operation)?;
                }
                Ok(refused)
            })
            .await?;
        match acknowledged {
            true => Ok(()),
            false => Err(RefusedInviteDismissError::NotRefusedInvite(operation)),
        }
    }

    /// Rename the store as an admin: the write journals the rename, which
    /// a pass claims, and records it to show (§5.6).
    pub async fn rename_store(&self, name: &str) -> Result<(), coven::SyncError> {
        let name = name.to_owned();
        let renamed = name.clone();
        self.admin_change(AdminTarget::LibraryName(renamed), move |sql| {
            Ok((sql.rename_store(&name)?, ()))
        })
        .await
    }

    /// Remove a member: the write journals the removal, which a pass
    /// claims, and records it to show (§5.6).
    pub async fn remove_member(&self, member: &coven::MemberId) -> Result<(), coven::SyncError> {
        let member = *member;
        self.admin_change(AdminTarget::Member(member), move |sql| {
            Ok((sql.remove_member(&member)?, ()))
        })
        .await
    }

    /// Remove a device, journaled and recorded as a removal is, and say
    /// what is left to do at the provider.
    pub async fn remove_device(
        &self,
        device: coven::DeviceId,
    ) -> Result<Option<coven::ProviderSignOut>, coven::SyncError> {
        self.admin_change(AdminTarget::Device(device), move |sql| sql.remove_device(device)).await
    }

    /// Change a member's role, journaled and recorded as a removal is.
    pub async fn set_member_role(
        &self,
        member: &coven::MemberId,
        role: coven::MemberRole,
    ) -> Result<(), coven::SyncError> {
        let member = *member;
        self.admin_change(AdminTarget::Role(member, role), move |sql| {
            Ok((sql.set_member_role(&member, role)?, ()))
        })
        .await
    }

    /// Approve an invite's request: the write journals the approval,
    /// which a pass binds, and records it to show by the name the person
    /// typed, which their request carries; a member's new-keys request carries
    /// none, and the row reads their profile (§5.6).
    pub async fn approve_join_request(
        &self,
        request: &coven::JoinRequest,
    ) -> Result<(), coven::SyncError> {
        let name = match &request.joiner {
            coven::Joiner::NewPerson { name } => Some(name.clone()),
            coven::Joiner::MemberKeys => None,
        };
        let request = request.clone();
        self.admin_change(AdminTarget::Approval(request.member, name), move |sql| {
            Ok((Some(sql.approve_join_request(&request)?), ()))
        })
        .await
    }
}
