use std::borrow::Cow;
use std::time::SystemTime;

use bae_bridge::{BridgeLibrary, BridgeLibraryState};
use bae_bridge_playlists::BridgeSharing;
use bae_bridge_settings::{
    bridge_provider_sign_out_key, BridgeAdminChange, BridgeAdminChangeKind, BridgeAdminChangeState,
    BridgeDeviceStop, BridgeInvite, BridgeInviteProgress, BridgeInviteShown, BridgeJoinRequest,
    BridgeMemberAccess, BridgeMemberRole, BridgeNotRunningTone, BridgeOperationRejection,
    BridgeProviderSignOut,
};
use bae_bridge_shared::{
    bridge_cloud_provider_label_key, BridgeCloudProvider, BridgeCountdown, BridgeFolderLabel,
    BridgeFormerDeviceState, BridgeLibraryStanding, BridgeS3ProfileName, BridgeStandingState,
    BridgeStorageLocation, BridgeSyncCause, BridgeSyncRemoval, BridgeSyncShown, BridgeSyncTone,
};
use bae_bridge_shared::{BridgeMessage, BridgeMessageArg};

use super::{BridgeText, DisplayName, LocalizedFailure, Title};
use crate::strings::{DesktopTimeZone, Strings};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusTone {
    Neutral,
    Accent,
    Info,
    Success,
    Warning,
    Danger,
}

impl From<BridgeNotRunningTone> for StatusTone {
    fn from(tone: BridgeNotRunningTone) -> Self {
        match tone {
            BridgeNotRunningTone::Warning => Self::Warning,
            BridgeNotRunningTone::Danger => Self::Danger,
        }
    }
}

pub trait StatusWords {
    fn status_line(&self, strings: &Strings) -> Cow<'static, str>;
    fn status_tone(&self) -> StatusTone;
}

impl StatusWords for BridgeSyncShown {
    fn status_line(&self, strings: &Strings) -> Cow<'static, str> {
        strings.message(&self.status)
    }

    fn status_tone(&self) -> StatusTone {
        match self.tone {
            BridgeSyncTone::Neutral => StatusTone::Neutral,
            BridgeSyncTone::Success => StatusTone::Success,
            BridgeSyncTone::Warning => StatusTone::Warning,
            BridgeSyncTone::Danger => StatusTone::Danger,
        }
    }
}

pub trait SyncWords: StatusWords {
    fn short_status_line(&self, strings: &Strings) -> Cow<'static, str>;
    /// Why the state is what it is, in this computer's terms. A moment in it is a time of day when
    /// it is on the day of `now` in `zone`, the device's, and a date when it is not. `zone` is
    /// `None` when it could not be read, and the line then names no moment.
    fn cause_line(
        &self,
        now: SystemTime,
        zone: Option<&DesktopTimeZone>,
        strings: &Strings,
    ) -> Option<Cow<'static, str>>;
    fn cause_countdown(&self) -> Option<&BridgeCountdown>;
}

/// That the computer that keeps the library does not answer, and since when, what this computer
/// plays until it does, and what waits here to go out.
fn not_reached_line(
    computer: &str,
    since: Option<String>,
    unsent_changes: bool,
    strings: &Strings,
) -> Cow<'static, str> {
    let computer = BridgeMessageArg::new("computer", computer.to_owned());
    let (key, args) = match since {
        Some(since) => {
            let since = BridgeMessageArg::new("since", since);
            ("core.sync.cause.computer_not_reached", vec![computer, since])
        }
        None => ("core.sync.cause.computer_never_reached", vec![computer]),
    };
    let unanswered = strings.message(&BridgeMessage { key: key.into(), args });
    let plays = text!(strings, Core, "ui.gpui.sync.cause.plays_meanwhile");
    let unsent =
        unsent_changes.then(|| text!(strings, Core, "core.sync.cause.unsent_until_it_answers"));
    let lines: Vec<_> = [Some(unanswered), Some(plays), unsent].into_iter().flatten().collect();
    Cow::Owned(lines.join(" "))
}

/// What happens to this computer's changes while it is signed out of the
/// provider. A library on S3, on a computer or at bae cloud has no sign-in, so
/// its line names none.
fn signed_out_line(provider: &BridgeCloudProvider, strings: &Strings) -> Cow<'static, str> {
    match provider {
        BridgeCloudProvider::S3
        | BridgeCloudProvider::OwnComputer
        | BridgeCloudProvider::StorageService => {
            text!(strings, Core, "ui.gpui.sync.cause.changes_stay")
        }
        BridgeCloudProvider::Dropbox
        | BridgeCloudProvider::OneDrive
        | BridgeCloudProvider::CloudKit => {
            let provider = provider.display_name(strings).into_owned();
            strings.message(&BridgeMessage {
                key: "ui.gpui.sync.cause.sign_in_again".into(),
                args: vec![BridgeMessageArg::new("provider", provider)],
            })
        }
    }
}

/// Why this computer can't reach the library, and whom to ask. A library on S3
/// or on a computer names no provider.
fn no_access_line(provider: &BridgeCloudProvider, strings: &Strings) -> Cow<'static, str> {
    match provider {
        BridgeCloudProvider::S3 => text!(strings, Core, "ui.gpui.sync.cause.no_access_s3"),
        BridgeCloudProvider::OwnComputer => {
            text!(strings, Core, "core.error.storage.not_admitted")
        }
        BridgeCloudProvider::Dropbox
        | BridgeCloudProvider::OneDrive
        | BridgeCloudProvider::CloudKit
        | BridgeCloudProvider::StorageService => {
            let provider = provider.display_name(strings).into_owned();
            strings.message(&BridgeMessage {
                key: "ui.gpui.sync.cause.no_access".into(),
                args: vec![BridgeMessageArg::new("provider", provider)],
            })
        }
    }
}

/// When sync last finished, as the time since, and nothing before it ever did.
pub trait LastSyncedWords {
    fn last_synced_line(&self, now: SystemTime, strings: &Strings) -> Option<String>;
}

impl SyncWords for BridgeSyncShown {
    fn short_status_line(&self, strings: &Strings) -> Cow<'static, str> {
        strings.message(&self.short_status)
    }

    fn cause_line(
        &self,
        now: SystemTime,
        zone: Option<&DesktopTimeZone>,
        strings: &Strings,
    ) -> Option<Cow<'static, str>> {
        Some(match self.cause.as_ref()? {
            BridgeSyncCause::Message { message, .. } => strings.message(message),
            BridgeSyncCause::AwaitingFreshCopy => {
                text!(strings, Core, "ui.gpui.sync.cause.fresh_copy")
            }
            BridgeSyncCause::Offline { unsent_changes: false } => {
                text!(strings, Core, "ui.gpui.sync.cause.offline")
            }
            BridgeSyncCause::Offline { unsent_changes: true } => {
                text!(strings, Core, "ui.gpui.sync.cause.offline_unsent")
            }
            BridgeSyncCause::ComputerNotReached { computer, since, unsent_changes } => {
                let since = since
                    .zip(zone)
                    .and_then(|(since, zone)| strings.time_or_date(since, now, zone));
                not_reached_line(computer, since, *unsent_changes, strings)
            }
            // These desktops let bae use the local network without asking the person.
            BridgeSyncCause::LocalNetworkOff { computer } => strings.message(&BridgeMessage {
                key: "core.sync.cause.local_network_off".into(),
                args: vec![BridgeMessageArg::new("computer", computer.clone())],
            }),
            BridgeSyncCause::NotReachable => {
                text!(strings, Core, "ui.gpui.sync.cause.not_reachable")
            }
            BridgeSyncCause::SharedCopyMissing => {
                text!(strings, Core, "ui.gpui.sync.cause.shared_copy_missing")
            }
            BridgeSyncCause::SharedCopyRefused => {
                text!(strings, Core, "ui.gpui.sync.cause.shared_copy_refused")
            }
            BridgeSyncCause::NoAccess { provider } => no_access_line(provider, strings),
            BridgeSyncCause::ClockWrong => {
                text!(strings, Core, "ui.gpui.sync.cause.clock_wrong")
            }
            BridgeSyncCause::Removed { removal: BridgeSyncRemoval::Device } => {
                text!(strings, Core, "ui.gpui.sync.cause.removed_computer")
            }
            BridgeSyncCause::Removed { removal: BridgeSyncRemoval::Member } => {
                text!(strings, Core, "ui.gpui.sync.cause.removed_member")
            }
            BridgeSyncCause::DeviceDiskFull => {
                text!(strings, Core, "ui.gpui.sync.cause.disk_full")
            }
            BridgeSyncCause::DeviceReplaced => {
                text!(strings, Core, "ui.gpui.sync.replaced_computer")
            }
            BridgeSyncCause::DeviceKeysUnreadable => {
                text!(strings, Core, "ui.gpui.sync.cause.keyring_locked")
            }
            BridgeSyncCause::BaeProblemOnDevice => {
                text!(strings, Core, "ui.gpui.sync.cause.problem_on_computer")
            }
            BridgeSyncCause::EnterNewRestoreCode { made_on } => {
                let enter = text!(strings, Core, "ui.gpui.sync.cause.enter_new_restore_code");
                match made_on {
                    Some(made_on) => Cow::Owned(format!("{} {enter}", strings.message(made_on))),
                    None => enter,
                }
            }
            BridgeSyncCause::SignedOut { provider } => signed_out_line(provider, strings),
            // These desktops offer no iCloud; its line is iCloud's sign-out.
            BridgeSyncCause::ICloudAccountRefused => {
                signed_out_line(&BridgeCloudProvider::CloudKit, strings)
            }
        })
    }

    fn cause_countdown(&self) -> Option<&BridgeCountdown> {
        match &self.cause {
            Some(BridgeSyncCause::Message { countdown, .. }) => countdown.as_ref(),
            _ => None,
        }
    }
}

impl LastSyncedWords for BridgeSyncShown {
    fn last_synced_line(&self, now: SystemTime, strings: &Strings) -> Option<String> {
        self.last_synced.map(|date| strings.relative_time(date, now))
    }
}

impl LastSyncedWords for BridgeLibraryStanding {
    fn last_synced_line(&self, now: SystemTime, strings: &Strings) -> Option<String> {
        self.last_synced.map(|date| strings.relative_time(date, now))
    }
}

impl StatusWords for BridgeLibraryStanding {
    fn status_line(&self, strings: &Strings) -> Cow<'static, str> {
        match &self.state {
            BridgeStandingState::UnsentChanges => text!(strings, Localizable, "Unsent changes"),
            BridgeStandingState::Sync { shown } => shown.status_line(strings),
        }
    }

    fn status_tone(&self) -> StatusTone {
        match &self.state {
            BridgeStandingState::UnsentChanges => StatusTone::Warning,
            BridgeStandingState::Sync { shown } => shown.status_tone(),
        }
    }
}

impl Title for BridgeLibrary {
    fn title(&self, strings: &Strings) -> Cow<'_, str> {
        match &self.name {
            Some(name) => Cow::Borrowed(name),
            None => text!(strings, Core, "core.library.name_unreadable"),
        }
    }
}

pub trait LibraryStateWords {
    fn state_line(&self, strings: &Strings) -> Option<Cow<'_, str>>;
    fn is_openable(&self) -> bool;
}

impl LibraryStateWords for BridgeLibrary {
    fn state_line(&self, strings: &Strings) -> Option<Cow<'_, str>> {
        match &self.state {
            BridgeLibraryState::Openable { .. } => None,
            BridgeLibraryState::NameUnreadable => Some(Cow::Borrowed(&self.id)),
            BridgeLibraryState::Unreadable { error } => {
                error.localized_line(strings).map(Cow::Owned)
            }
            BridgeLibraryState::ResetUnfinished { line, .. } => Some(strings.message(line)),
            BridgeLibraryState::RestoreUnfinished { line_key }
            | BridgeLibraryState::DeletionUnfinished { line_key } => {
                Some(strings.core(line_key, &[]))
            }
        }
    }

    fn is_openable(&self) -> bool {
        matches!(self.state, BridgeLibraryState::Openable { .. })
    }
}

pub fn cloud_provider_name(
    provider: Option<BridgeCloudProvider>,
    strings: &Strings,
) -> Cow<'static, str> {
    if let Some(key) = bridge_cloud_provider_label_key(provider.clone()) {
        return strings.core(&key, &[]);
    }
    Cow::Borrowed(match provider {
        Some(BridgeCloudProvider::CloudKit) => "iCloud",
        Some(BridgeCloudProvider::Dropbox) => "Dropbox",
        Some(BridgeCloudProvider::OneDrive) => "OneDrive",
        Some(BridgeCloudProvider::StorageService) => "bae cloud",
        Some(BridgeCloudProvider::S3 | BridgeCloudProvider::OwnComputer) | None => {
            unreachable!("the bridge supplies the provider's label")
        }
    })
}

impl DisplayName for BridgeCloudProvider {
    fn display_name(&self, strings: &Strings) -> Cow<'_, str> {
        cloud_provider_name(Some(self.clone()), strings)
    }
}

impl DisplayName for BridgeStorageLocation {
    /// The provider's name, or what its person calls the computer that keeps the library.
    fn display_name(&self, strings: &Strings) -> Cow<'_, str> {
        let provider = match self {
            Self::OwnComputer { computer: Some(computer) } => return Cow::Borrowed(computer),
            Self::OwnComputer { computer: None } => BridgeCloudProvider::OwnComputer,
            Self::S3 { .. } => BridgeCloudProvider::S3,
            Self::Dropbox { .. } => BridgeCloudProvider::Dropbox,
            Self::OneDrive { .. } => BridgeCloudProvider::OneDrive,
            Self::CloudKit { .. } => BridgeCloudProvider::CloudKit,
            Self::StorageService => BridgeCloudProvider::StorageService,
        };
        cloud_provider_name(Some(provider), strings)
    }
}

impl DisplayName for BridgeS3ProfileName {
    fn display_name(&self, _strings: &Strings) -> Cow<'_, str> {
        Cow::Borrowed(match self {
            Self::Aws => "AWS S3",
            Self::Gcs => "Google Cloud Storage",
            Self::R2 => "Cloudflare R2",
            Self::RustFs => "RustFS",
            Self::SeaweedFs => "SeaweedFS",
            Self::CephRgw => "Ceph RGW",
            Self::VersityGw => "Versity Gateway",
        })
    }
}

/// What the S3 key behind a person's or an invite's access says; nothing for
/// an account.
pub trait MemberAccessWords {
    /// The key's id as a member or invite shows it.
    fn key_line(&self, strings: &Strings) -> Option<Cow<'static, str>>;
    /// Below an invite's code: if nobody joins with it, the person deletes its
    /// key in the provider's console.
    fn unused_invite_line(&self, strings: &Strings) -> Option<Cow<'static, str>>;
    /// What removing a member or cancelling an invite leaves the person to do:
    /// delete its key in the provider's console, since bae keeps no record of
    /// it.
    fn forget_line(&self, strings: &Strings) -> Option<Cow<'static, str>>;
}

impl MemberAccessWords for BridgeMemberAccess {
    fn key_line(&self, strings: &Strings) -> Option<Cow<'static, str>> {
        let Self::S3AccessKey { access_key_id } = self else { return None };
        Some(text!(strings, Core, "core.access_key.id", access_key_id.as_str()))
    }

    fn unused_invite_line(&self, strings: &Strings) -> Option<Cow<'static, str>> {
        let Self::S3AccessKey { access_key_id } = self else { return None };
        Some(text!(strings, Core, "core.access_key.unused_invite", access_key_id.as_str()))
    }

    fn forget_line(&self, strings: &Strings) -> Option<Cow<'static, str>> {
        let Self::S3AccessKey { access_key_id } = self else { return None };
        Some(text!(strings, Core, "core.access_key.forget", access_key_id.as_str()))
    }
}

pub trait StorageAccountWords {
    fn account_line(&self, strings: &Strings) -> Cow<'_, str>;
    fn account_label(&self) -> Option<&str>;
    fn folder_label(&self) -> Option<&BridgeFolderLabel>;
}

impl StorageAccountWords for BridgeStorageLocation {
    fn account_line(&self, strings: &Strings) -> Cow<'_, str> {
        let name = self.display_name(strings);
        match self {
            Self::S3 { bucket, region, endpoint, .. } => text!(
                strings,
                Localizable,
                "%@ · %@ (%@)",
                name,
                bucket,
                endpoint.as_deref().unwrap_or(region)
            ),
            _ => match self.account_label() {
                Some(account) => text!(strings, Localizable, "%@ · %@", name, account),
                None => name,
            },
        }
    }

    fn account_label(&self) -> Option<&str> {
        match self {
            Self::Dropbox { account_label, .. } | Self::OneDrive { account_label, .. } => {
                account_label.as_deref()
            }
            Self::S3 { .. }
            | Self::CloudKit { .. }
            | Self::OwnComputer { .. }
            | Self::StorageService => None,
        }
    }

    fn folder_label(&self) -> Option<&BridgeFolderLabel> {
        match self {
            Self::Dropbox { folder_label, .. } | Self::OneDrive { folder_label, .. } => {
                folder_label.as_ref()
            }
            Self::S3 { .. }
            | Self::CloudKit { .. }
            | Self::OwnComputer { .. }
            | Self::StorageService => None,
        }
    }
}

impl BridgeText for BridgeProviderSignOut {
    fn text(&self, strings: &Strings) -> String {
        let line = strings.core(&bridge_provider_sign_out_key(self.clone()), &[]);
        match self {
            Self::RemoveAppAccess { provider } => {
                text!(strings, Localizable, "%@: %@", provider.display_name(strings), line)
                    .into_owned()
            }
            Self::RemoveFromAppleAccount => line.into_owned(),
        }
    }
}

pub trait Label {
    fn label(&self, strings: &Strings) -> Cow<'static, str>;
}

impl Label for BridgeDeviceStop {
    fn label(&self, strings: &Strings) -> Cow<'static, str> {
        match self {
            Self::Removed => {
                text!(strings, Localizable, "This device was removed from the library.")
            }
            Self::Replaced => {
                text!(strings, Localizable, "A restore replaced this device’s copy of the library.")
            }
            Self::Copied => text!(
                strings,
                Localizable,
                "Another copy of this device’s library is syncing as this device."
            ),
            Self::MemberKeysReplaced => {
                text!(strings, Localizable, "Your keys were replaced on another of your devices.")
            }
        }
    }
}

impl Label for BridgeOperationRejection {
    fn label(&self, strings: &Strings) -> Cow<'static, str> {
        match self {
            Self::StoreOwner => text!(
                strings,
                Localizable,
                "The account that owns the library’s cloud home cannot be removed."
            ),
            Self::PersonGone => {
                text!(strings, Localizable, "That person is no longer in the library.")
            }
            Self::DeviceGone => {
                text!(strings, Localizable, "That device is no longer in the library.")
            }
            Self::CircleGone => text!(strings, Localizable, "That circle no longer exists."),
            Self::NoAdminLeft => {
                text!(strings, Localizable, "The library would have no admin left.")
            }
            Self::KeysAlreadyUsed => text!(strings, Localizable, "Those keys are already in use."),
            Self::MemberKeysChanged => {
                text!(strings, Localizable, "That person’s keys were replaced in the meantime.")
            }
            Self::NotAllowed => {
                text!(strings, Localizable, "This device is not allowed to make that change.")
            }
            Self::KeepsLibrary => text!(
                strings,
                Localizable,
                "The computer that keeps the library cannot be removed from it."
            ),
            Self::AdmissionTooLarge => text!(
                strings,
                Localizable,
                "The library has changed its keys too many times to send them all to a new device."
            ),
        }
    }
}

impl Label for BridgeFormerDeviceState {
    fn label(&self, strings: &Strings) -> Cow<'static, str> {
        match self {
            Self::Removed => text!(strings, Localizable, "Removed"),
            Self::Replaced => text!(strings, Localizable, "Replaced"),
        }
    }
}

impl Label for BridgeMemberRole {
    fn label(&self, strings: &Strings) -> Cow<'static, str> {
        match self {
            Self::Admin => text!(strings, Localizable, "Admin"),
            Self::Member => text!(strings, Localizable, "Member"),
        }
    }
}

pub trait MemberRoleWords: Label {
    fn change_label(&self, strings: &Strings) -> Cow<'static, str>;
}

impl MemberRoleWords for BridgeMemberRole {
    fn change_label(&self, strings: &Strings) -> Cow<'static, str> {
        match self {
            Self::Admin => text!(strings, Membership, "Make admin"),
            Self::Member => text!(strings, Membership, "Make member"),
        }
    }
}

impl Label for BridgeSharing {
    fn label(&self, strings: &Strings) -> Cow<'static, str> {
        match self {
            Self::Private => text!(strings, Localizable, "Only me"),
            Self::Household => text!(strings, Localizable, "Everyone"),
        }
    }
}

pub trait SharingWords: Label {
    fn note(&self, strings: &Strings) -> Cow<'static, str>;
}

impl SharingWords for BridgeSharing {
    fn note(&self, strings: &Strings) -> Cow<'static, str> {
        match self {
            Self::Private => text!(strings, Localizable, "Only you see this playlist."),
            Self::Household => text!(strings, Localizable, "Everyone in the library sees this playlist and can play it. Only you can change it."),
        }
    }
}

pub trait AdminChangeWords {
    fn asked(&self, strings: &Strings) -> Cow<'static, str>;
    fn ended_why(&self, strings: &Strings) -> Option<Cow<'static, str>>;
}

impl AdminChangeWords for BridgeAdminChange {
    fn asked(&self, strings: &Strings) -> Cow<'static, str> {
        let fallback = text!(strings, Localizable, "This person");
        match &self.change {
            BridgeAdminChangeKind::RenameLibrary { name } => {
                text!(strings, Localizable, "Rename the library to %@", name)
            }
            BridgeAdminChangeKind::SetRole { member_name, role, .. } => {
                let name = member_name.as_deref().unwrap_or(&fallback);
                match role {
                    BridgeMemberRole::Admin => {
                        text!(strings, Localizable, "Make %@ an admin", name)
                    }
                    BridgeMemberRole::Member => {
                        text!(strings, Localizable, "Make %@ a member", name)
                    }
                }
            }
            BridgeAdminChangeKind::RemoveMember { member_name, .. } => text!(
                strings,
                Localizable,
                "Remove %@",
                member_name.as_deref().unwrap_or(&fallback)
            ),
            BridgeAdminChangeKind::RemoveDevice { name: Some(name), .. } => {
                text!(strings, Localizable, "Remove %@", name)
            }
            BridgeAdminChangeKind::RemoveDevice { name: None, .. } => {
                text!(strings, Localizable, "Remove a device")
            }
            BridgeAdminChangeKind::Approve { member_name, .. } => text!(
                strings,
                Localizable,
                "Let %@ in",
                member_name.as_deref().unwrap_or(&fallback)
            ),
        }
    }

    fn ended_why(&self, strings: &Strings) -> Option<Cow<'static, str>> {
        match &self.state {
            BridgeAdminChangeState::Waiting | BridgeAdminChangeState::Done => None,
            BridgeAdminChangeState::Refused { reason } => Some(reason.label(strings)),
            BridgeAdminChangeState::Stopped { stop } => Some(stop.label(strings)),
        }
    }
}

pub trait InviteProgress {
    fn request_to_decide(&self) -> Option<&BridgeJoinRequest>;
}

impl InviteProgress for BridgeInvite {
    fn request_to_decide(&self) -> Option<&BridgeJoinRequest> {
        match &self.shown {
            BridgeInviteShown::Code {
                progress: BridgeInviteProgress::Deciding { request },
                ..
            } => Some(request),
            _ => None,
        }
    }
}
