use std::borrow::Cow;
use std::time::SystemTime;

use bae_bridge::{BridgeLibrary, BridgeLibraryState};
use bae_bridge_playback::{
    bridge_airplay_code_digits, bridge_airplay_code_field_key, bridge_airplay_code_message_key,
    BridgeAirPlayCodeRequest, BridgeRendererKind,
};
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
use crate::strings::{Argument, Strings};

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
        strings.core(&self.status_key, &[])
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
    /// Why the state is what it is, in this computer's terms.
    fn cause_line(&self, strings: &Strings) -> Option<Cow<'static, str>>;
    fn cause_countdown(&self) -> Option<&BridgeCountdown>;
}

/// What happens to this computer's changes while it is signed out of the
/// provider. An S3 library has no sign-in, so its line names none.
fn signed_out_line(provider: &BridgeCloudProvider, strings: &Strings) -> Cow<'static, str> {
    match provider {
        BridgeCloudProvider::S3 => text!(strings, Core, "ui.gpui.sync.cause.changes_stay"),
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

/// Why this computer can't reach the library, and whom to ask. An S3 library
/// names its storage and no provider.
fn no_access_line(provider: &BridgeCloudProvider, strings: &Strings) -> Cow<'static, str> {
    match provider {
        BridgeCloudProvider::S3 => text!(strings, Core, "ui.gpui.sync.cause.no_access_s3"),
        BridgeCloudProvider::Dropbox
        | BridgeCloudProvider::OneDrive
        | BridgeCloudProvider::CloudKit => {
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
        strings.core(&self.short_status_key, &[])
    }

    fn cause_line(&self, strings: &Strings) -> Option<Cow<'static, str>> {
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
            BridgeLibraryState::ReplacementUnfinished { line_key, .. }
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
        Some(BridgeCloudProvider::S3) | None => {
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
    fn display_name(&self, strings: &Strings) -> Cow<'_, str> {
        let provider = match self {
            Self::S3 { .. } => BridgeCloudProvider::S3,
            Self::Dropbox { .. } => BridgeCloudProvider::Dropbox,
            Self::OneDrive { .. } => BridgeCloudProvider::OneDrive,
            Self::CloudKit { .. } => BridgeCloudProvider::CloudKit,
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
            Self::S3 { .. } | Self::CloudKit { .. } => None,
        }
    }

    fn folder_label(&self) -> Option<&BridgeFolderLabel> {
        match self {
            Self::Dropbox { folder_label, .. } | Self::OneDrive { folder_label, .. } => {
                folder_label.as_ref()
            }
            Self::S3 { .. } | Self::CloudKit { .. } => None,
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

pub trait ProductName {
    fn product_name(&self) -> &'static str;
}

impl ProductName for BridgeRendererKind {
    fn product_name(&self) -> &'static str {
        match self {
            Self::Cast => "Chromecast",
            Self::AirPlay => "AirPlay",
            Self::Dlna => "UPnP",
        }
    }
}

pub trait AirPlayCodeWords {
    fn localized_message(&self, receiver: &str, strings: &Strings) -> Cow<'static, str>;
    fn localized_field_line(&self, strings: &Strings) -> Option<Cow<'static, str>>;
}

impl AirPlayCodeWords for BridgeAirPlayCodeRequest {
    fn localized_message(&self, receiver: &str, strings: &Strings) -> Cow<'static, str> {
        let key = bridge_airplay_code_message_key(*self);
        match key.as_str() {
            "core.airplay.code.message.pin_every_cast"
            | "core.airplay.code.message.pin_pairing_lost"
            | "core.airplay.code.message.password_pairing_lost" => {
                strings.core(&key, &[("receiver", Argument::Text(receiver))])
            }
            _ => strings.core(&key, &[]),
        }
    }

    fn localized_field_line(&self, strings: &Strings) -> Option<Cow<'static, str>> {
        let key = bridge_airplay_code_field_key(*self)?;
        match (key.as_str(), bridge_airplay_code_digits(self.code)) {
            ("core.airplay.code.field.pin_shape", Some(digits)) => {
                Some(strings.core(&key, &[("digits", Argument::integer(&digits))]))
            }
            _ => Some(strings.core(&key, &[])),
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
