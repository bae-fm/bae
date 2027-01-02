// uniffi names a custom type by a single identifier, and drops one given as a
// path without an error.
use coven::KeeperStop;

// Why the computer or the service that keeps the library stopped this device,
// in text that only core reads: the apps carry it back with the error that has
// it.
uniffi::custom_type!(KeeperStop, String, {
    remote,
    try_lift: |text| Ok(serde_json::from_str(&text)?),
    lower: |stop| serde_json::json!(stop).to_string(),
});

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeStorageFailure {
    ProviderUnavailable,
    AccessNotRegistered {
        required: crate::BridgeOAuthAccess,
    },
    AccessNotGranted {
        required: crate::BridgeOAuthAccess,
    },
    DropboxAppFolderNotShareable,
    /// No address of the computer that keeps the library answered as that
    /// computer.
    ComputerNotReached,
    /// The computer that keeps the library answers, and can't serve the
    /// request now.
    ComputerUnavailable,
    /// The computer that answered keeps another library.
    AnotherStore,
    /// The computer or the service that keeps the library says this device is
    /// no longer in it. Core classes it as the removal or the reset it is
    /// before an error reaches the apps.
    Stopped {
        stop: KeeperStop,
    },
    /// The library has not let this device in.
    NotAdmitted {
        /// The invite or the pairing has ended too.
        ended: bool,
    },
    InviteEnded,
    /// The computer that keeps the library can't read the file this asks for.
    Original {
        problem: BridgeOriginalProblem,
    },
    Network,
    Corrupted,
    Authentication,
    PermissionDenied,
    NotFound,
    AlreadyExists,
    Conflict,
    ContainerNotFound,
    RegionMismatch,
    OwnLocationRequired,
    StoreExists,
    ClockSkew,
    QuotaExceeded,
    /// The library has no room at the storage service for what was sent.
    StorageFull {
        full: BridgeStorageFull,
    },
    /// The storage service takes no such permit for the library.
    PermitRefused {
        refusal: BridgePermitRefusal,
    },
    RateLimited,
    InvalidConfiguration,
    Refused,
    Protocol,
    InvalidPath,
    InvalidRange,
    NotStoreOwner,
    InviteeIsStoreOwner,
    AccountIdUnavailable,
    InvitationMismatch,
    SessionMismatch,
    SessionExpired,
    InvalidPart,
    SingleRequestTooLarge {
        size: u64,
        limit: u64,
    },
    CopyTooLarge {
        size: u64,
        limit: u64,
    },
    Encoding,
    File,
    MemberKeysMissing,
    CatchUpRequired,
    /// The provider refused to share the library's folder for good, for a
    /// reason only a person can fix; it ends the invite whose grant met it.
    SharingRefused {
        refusal: BridgeSharingRefusal,
    },
    Bug,
}

/// What is wrong with a file that a person imported and the library still
/// reads where it is. Mirrors `coven::OriginalProblem`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeOriginalProblem {
    Missing,
    Changed,
    PermissionDenied,
    Unreadable,
}

mirror_enum! {
    BridgeOriginalProblem = coven::OriginalProblem,
    from_core: pub fn,
    into_core: pub fn,
    variants: { Missing, Changed, PermissionDenied, Unreadable },
}

/// Why a storage service has no room in a library. Mirrors `coven::StorageFull`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct BridgeStorageFull {
    /// What is full.
    pub limit: BridgeStorageLimit,
    /// How many bytes it may have.
    pub amount: u64,
    /// How many bytes it has, with the uploads under way.
    pub used: u64,
}

mirror_struct! {
    BridgeStorageFull = coven::StorageFull,
    from_core: pub fn,
    into_core: pub fn,
    fields: { limit: (BridgeStorageLimit), amount, used },
}

/// What a storage service counts of a library. Mirrors `coven::StorageLimit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeStorageLimit {
    /// The library's amount of storage.
    Amount,
    /// The library's amount, which has ended: the library takes no new file.
    Ended,
    /// The covers that a full or closed library still takes.
    BoundFiles,
    /// What devices sync by.
    SyncObjects,
}

mirror_enum! {
    BridgeStorageLimit = coven::StorageLimit,
    from_core: fn,
    into_core: fn,
    variants: { Amount, Ended, BoundFiles, SyncObjects },
}

/// Why a storage service refuses a permit. Mirrors `coven::PermitRefusal`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePermitRefusal {
    /// Whoever runs the service did not sign it.
    NotSigned,
    /// It is for another library.
    AnotherLibrary,
    /// The library took a later one.
    Replaced,
}

mirror_enum! {
    BridgePermitRefusal = coven::PermitRefusal,
    from_core: pub fn,
    into_core: pub fn,
    variants: { NotSigned, AnotherLibrary, Replaced },
}

/// Why sharing the library's folder was refused for good (§5.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeSharingRefusal {
    /// The provider has no account for the invited address.
    InvalidAddress,
    /// The inviting account's email is unverified.
    EmailUnverified,
    /// The inviting account's team doesn't share outside the team.
    TeamSharingOff,
    /// The inviting account's plan has no sharing.
    PlanWithoutSharing,
    /// The folder holds as many members or invitations as the inviting
    /// account's plan allows.
    TooManyMembers,
}

mirror_enum! {
 BridgeSharingRefusal = coven::SharingRefusal,
 from_core: pub fn,
 into_core: pub fn,
 variants: {
InvalidAddress,
EmailUnverified,
TeamSharingOff,
PlanWithoutSharing,
TooManyMembers,
 },
}

impl BridgeSharingRefusal {
    /// The core string that says what went wrong and what to fix.
    pub fn loc_key(self) -> &'static str {
        match self {
            Self::InvalidAddress => "core.invite.refused.invalid_address",
            Self::EmailUnverified => "core.invite.refused.email_unverified",
            Self::TeamSharingOff => "core.invite.refused.team_sharing_off",
            Self::PlanWithoutSharing => "core.invite.refused.plan_without_sharing",
            Self::TooManyMembers => "core.invite.refused.too_many_members",
        }
    }
}

mirror_enum! {
 BridgeStorageFailure = coven::StorageFailure,
 from_core: pub fn,
 into_core: pub fn,
 variants: {
ProviderUnavailable,
AccessNotRegistered { required: (crate::BridgeOAuthAccess) },
AccessNotGranted { required: (crate::BridgeOAuthAccess) },
DropboxAppFolderNotShareable,
ComputerNotReached,
ComputerUnavailable,
AnotherStore,
Stopped(stop),
NotAdmitted { ended },
InviteEnded,
Original(problem: (BridgeOriginalProblem)),
Network,
Corrupted,
Authentication,
PermissionDenied,
NotFound,
AlreadyExists,
Conflict,
ContainerNotFound,
RegionMismatch,
OwnLocationRequired,
StoreExists,
ClockSkew,
QuotaExceeded,
StorageFull(full: (BridgeStorageFull)),
PermitRefused(refusal: (BridgePermitRefusal)),
RateLimited,
InvalidConfiguration,
Refused,
Protocol,
InvalidPath,
InvalidRange,
NotStoreOwner,
InviteeIsStoreOwner,
AccountIdUnavailable,
InvitationMismatch,
SessionMismatch,
SessionExpired,
InvalidPart,
SingleRequestTooLarge {
        size,
        limit,
    },
CopyTooLarge {
        size,
        limit,
    },
Encoding,
File,
MemberKeysMissing,
CatchUpRequired,
SharingRefused(refusal: (crate::BridgeSharingRefusal)),
Bug,
 },
}

pub fn storage_failure_key(failure: BridgeStorageFailure) -> &'static str {
    match failure {
        BridgeStorageFailure::ProviderUnavailable => "core.error.storage.provider_unavailable",
        BridgeStorageFailure::AccessNotRegistered { .. } => {
            "core.error.storage.access_not_registered"
        }
        BridgeStorageFailure::AccessNotGranted { .. } => "core.error.storage.access_not_granted",
        BridgeStorageFailure::DropboxAppFolderNotShareable => {
            "core.error.storage.dropbox_app_folder_not_shareable"
        }
        BridgeStorageFailure::ComputerNotReached => "core.error.storage.computer_not_reached",
        BridgeStorageFailure::ComputerUnavailable => "core.error.storage.computer_unavailable",
        BridgeStorageFailure::AnotherStore => "core.error.storage.another_library",
        BridgeStorageFailure::Stopped { .. } => "core.pending.reason.removed",
        BridgeStorageFailure::NotAdmitted { .. } => "core.error.storage.not_admitted",
        BridgeStorageFailure::InviteEnded => "core.error.storage.invite_ended",
        BridgeStorageFailure::Original { problem } => match problem {
            BridgeOriginalProblem::Changed => "core.pending.reason.file_changed",
            BridgeOriginalProblem::Missing
            | BridgeOriginalProblem::PermissionDenied
            | BridgeOriginalProblem::Unreadable => "core.pending.reason.file_unavailable",
        },
        BridgeStorageFailure::Network => "core.error.category.network",
        BridgeStorageFailure::Corrupted => "core.error.storage.corrupted",
        BridgeStorageFailure::Authentication => "core.error.category.credentials",
        BridgeStorageFailure::PermissionDenied => "core.error.cloud_setup.permission_denied",
        BridgeStorageFailure::NotFound => "core.error.storage.not_found",
        BridgeStorageFailure::AlreadyExists => "core.error.storage.already_exists",
        BridgeStorageFailure::Conflict => "core.error.storage.conflict",
        BridgeStorageFailure::ContainerNotFound => "core.error.cloud_setup.container_not_found",
        BridgeStorageFailure::RegionMismatch => "core.error.cloud_setup.region_mismatch",
        BridgeStorageFailure::OwnLocationRequired => "core.error.storage.own_location_required",
        BridgeStorageFailure::StoreExists => "core.error.cloud_setup.location_occupied",
        BridgeStorageFailure::ClockSkew => "core.error.storage.clock_skew",
        BridgeStorageFailure::QuotaExceeded => "core.error.cloud_setup.quota_exceeded",
        BridgeStorageFailure::StorageFull { full } => match full.limit {
            BridgeStorageLimit::Ended => "core.sync.cause.bae_cloud_closed",
            BridgeStorageLimit::Amount
            | BridgeStorageLimit::BoundFiles
            | BridgeStorageLimit::SyncObjects => "core.error.cloud_setup.quota_exceeded",
        },
        BridgeStorageFailure::RateLimited => "core.error.storage.rate_limited",
        BridgeStorageFailure::InvalidConfiguration => {
            "core.error.cloud_setup.invalid_configuration"
        }
        BridgeStorageFailure::Refused | BridgeStorageFailure::PermitRefused { .. } => {
            "core.pending.reason.refused"
        }
        BridgeStorageFailure::Protocol => "core.error.storage.invalid_response",
        BridgeStorageFailure::InvalidPath => "core.error.storage.invalid_request",
        BridgeStorageFailure::InvalidRange => "core.error.storage.invalid_request",
        BridgeStorageFailure::NotStoreOwner => "core.error.storage.not_store_owner",
        BridgeStorageFailure::InviteeIsStoreOwner => "core.error.storage.invitee_is_store_owner",
        BridgeStorageFailure::AccountIdUnavailable => "core.error.storage.account_id_unavailable",
        BridgeStorageFailure::InvitationMismatch => "core.error.storage.invitation_mismatch",
        BridgeStorageFailure::SessionMismatch => "core.error.storage.session_mismatch",
        BridgeStorageFailure::SessionExpired => "core.error.storage.session_expired",
        BridgeStorageFailure::InvalidPart => "core.error.storage.invalid_request",
        BridgeStorageFailure::SingleRequestTooLarge { .. } => {
            "core.error.storage.request_too_large"
        }
        BridgeStorageFailure::CopyTooLarge { .. } => "core.error.storage.request_too_large",
        BridgeStorageFailure::Encoding => "core.error.storage.invalid_response",
        BridgeStorageFailure::File => "core.error.storage.file",
        BridgeStorageFailure::MemberKeysMissing => "core.error.storage.member_keys_missing",
        BridgeStorageFailure::CatchUpRequired => "core.pending.reason.waits",
        BridgeStorageFailure::SharingRefused { refusal } => refusal.loc_key(),
        // A bug in coven's storage work, which the person can only report.
        BridgeStorageFailure::Bug => "core.error.category.internal",
    }
}
