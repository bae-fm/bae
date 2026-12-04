/// An admin change this device asked for, until the person dismisses its
/// outcome (§5.6).
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeAdminChange {
    /// The change's operation, which dismissing it names.
    pub operation: i64,
    pub change: BridgeAdminChangeKind,
    pub state: BridgeAdminChangeState,
}
/// The admin changes that show in one place, and whether the place has any,
/// which the read's statement answers.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeAdminChanges {
    pub changes: Vec<BridgeAdminChange>,
    pub any: bool,
}
impl BridgeAdminChanges {
    pub(crate) fn from_core(value: bae_members::admin_change::AdminChanges) -> Self {
        Self {
            changes: value.changes.into_iter().map(BridgeAdminChange::from_core).collect(),
            any: value.any,
        }
    }
}
/// What an admin change changes. A person without a profile has no name, nor
/// does a device this device hasn't read yet.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeAdminChangeKind {
    RenameLibrary { name: String },
    SetRole { member: String, member_name: Option<String>, role: super::BridgeMemberRole },
    RemoveMember { member: String, member_name: Option<String> },
    RemoveDevice { device: u64, name: Option<String> },
    Approve { member: String, member_name: Option<String> },
}
/// Where the app shows an admin change: next to what it changes. The app
/// shows a rename next to the library's name and a role change on that
/// person's page, which the member id names. It shows a removal of a person
/// or a device, and the approval that lets a person in, on the People and
/// devices screen.
#[derive(Debug, Clone, PartialEq, Eq, Hash, uniffi::Enum)]
pub enum BridgeAdminChangePlace {
    Library,
    Member { member: String },
    Members,
}
impl BridgeAdminChangePlace {
    /// Converts the place the app names, and returns a configuration error
    /// when its member id does not parse.
    pub(crate) fn into_core(
        self,
    ) -> Result<bae_members::admin_change::AdminChangePlace, super::BridgeError> {
        use bae_members::admin_change::AdminChangePlace;
        Ok(match self {
            Self::Library => AdminChangePlace::Library,
            Self::Member { member } => AdminChangePlace::Member(crate::from_app::member(&member)?),
            Self::Members => AdminChangePlace::Members,
        })
    }
}
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeAdminChangeState {
    /// Recorded on this device; sync hasn't published it yet.
    Waiting,
    /// The library has it.
    Done,
    /// The library refused it; nothing changed.
    Refused { reason: super::BridgeOperationRejection },
    /// This device stopped for good before the change was made.
    Stopped { stop: super::BridgeDeviceStop },
}
impl BridgeAdminChange {
    pub(crate) fn from_core(value: bae_members::admin_change::AdminChange) -> Self {
        use bae_members::admin_change::{AdminChangeKind, AdminChangeState};
        let bae_members::admin_change::AdminChange { operation, change, state } = value;
        Self {
            operation: operation.0,
            change: match change {
                AdminChangeKind::RenameLibrary { name } => {
                    BridgeAdminChangeKind::RenameLibrary { name }
                }
                AdminChangeKind::SetRole { member, member_name, role } => {
                    BridgeAdminChangeKind::SetRole {
                        member: member.0.to_string(),
                        member_name,
                        role: super::BridgeMemberRole::from_core(role),
                    }
                }
                AdminChangeKind::RemoveMember { member, member_name } => {
                    BridgeAdminChangeKind::RemoveMember {
                        member: member.0.to_string(),
                        member_name,
                    }
                }
                AdminChangeKind::Approve { member, member_name } => {
                    BridgeAdminChangeKind::Approve { member: member.0.to_string(), member_name }
                }
                AdminChangeKind::RemoveDevice { device, name } => {
                    BridgeAdminChangeKind::RemoveDevice { device: device.0, name }
                }
            },
            state: match state {
                AdminChangeState::Waiting => BridgeAdminChangeState::Waiting,
                AdminChangeState::Done => BridgeAdminChangeState::Done,
                AdminChangeState::Refused(reason) => BridgeAdminChangeState::Refused {
                    reason: super::BridgeOperationRejection::from_core(reason),
                },
                AdminChangeState::Stopped(stop) => BridgeAdminChangeState::Stopped {
                    stop: super::BridgeDeviceStop::from_core(stop),
                },
            },
        }
    }
}
