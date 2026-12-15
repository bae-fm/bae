/// An admin change this device asked for, until the person dismisses its
/// outcome (§5.6).
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeAdminChange {
    /// The change's operation, which dismissing it names.
    pub operation: i64,
    pub change: BridgeAdminChangeKind,
    pub state: BridgeAdminChangeState,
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
