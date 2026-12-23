//! The settings screens' pulls, each a
//! [`pulled_read!`](bae_bridge_shared::pulled_read) object.

use bae_bridge_shared::BridgeError;
use bae_store::live_query::LiveValues;

pulled_read! {
    #[cfg(desktop)]
    /// The Subsonic server besides the settings: what it is doing, the
    /// networks to choose from, and whether a password is saved.
    SubsonicSubscription:
        LiveValues<bae_app_desktop::SubsonicView> => crate::types::BridgeSubsonicView,
    converted by crate::types::BridgeSubsonicView::from_core,
    built by subsonic
}

pulled_read! {
    #[cfg(desktop)]
    /// What the MCP server is doing.
    McpServerStatusSubscription:
        LiveValues<bae_app_desktop::ServerStatus> => crate::types::BridgeServerStatus,
    converted by crate::types::BridgeServerStatus::from_core,
    built by mcp_server_status
}

pulled_read! {
    /// What this device keeps for the library: coven's byte measurements and
    /// the catalog image cache's, now and after each change.
    DeviceStorageSubscription:
        LiveValues<bae_app_base::DeviceStorage> => crate::types::BridgeDeviceStorage,
    converted by crate::types::BridgeDeviceStorage::from_core,
    built by device_storage
}

pulled_read! {
    /// This device's preferences for the library, as the settings screens
    /// show them.
    ConfigSubscription:
        LiveValues<crate::types::BridgeConfig> => crate::types::BridgeConfig,
    converted by |config: crate::types::BridgeConfig| config,
    built by config
}

pulled_read! {
    /// How this device saves, as the Saving settings and the save panel show
    /// it.
    SavingSubscription:
        LiveValues<crate::types::BridgeSaving> => crate::types::BridgeSaving,
    converted by |saving: crate::types::BridgeSaving| saving,
    built by saving
}

pulled_read! {
    /// The storage the library records, as the Storage and Sync settings and
    /// the invitations show it.
    RecordedStorageSubscription:
        LiveValues<crate::types::BridgeRecordedStorage> => crate::types::BridgeRecordedStorage,
    converted by |storage: crate::types::BridgeRecordedStorage| storage,
    built by recorded_storage
}

pulled_read! {
    /// One save preset as the format editor shows it, or none once the
    /// person deletes it.
    SavePresetSubscription:
        LiveValues<Option<crate::types::BridgeSavePreset>> => Option<crate::types::BridgeSavePreset>,
    converted by |preset: Option<crate::types::BridgeSavePreset>| preset,
    built by save_preset
}

pulled_read! {
    /// The save formats in the order a save panel's menu lists them, with the
    /// one its pop-up shows chosen: the format the person selected while a
    /// row holds it, else the format the last save used. One read for as long
    /// as the panel is open, whose selection moves in place.
    SaveChoiceSubscription:
        crate::app_services::LiveSaveChoice => Vec<crate::types::BridgeSaveChoiceRow>,
    converted by |rows: Vec<crate::types::BridgeSaveChoiceRow>| rows,
    built by save_choice
}

#[uniffi::export]
impl SaveChoiceSubscription {
    /// Show the format `preset_id` from now on, or the last used format
    /// while no row holds it.
    pub fn select(&self, preset_id: String) -> Result<(), BridgeError> {
        self.inner.set(preset_id).map(|_revision| ()).map_err(BridgeError::from)
    }
}

pulled_read! {
    /// The store's members and their devices.
    MembersSubscription: LiveValues<crate::types::BridgeMembership> => crate::types::BridgeMembership,
    converted by |value: crate::types::BridgeMembership| value,
    built by members
}

pulled_read! {
    /// The person using this device, the other people, and how many people and
    /// devices the library has.
    MembersViewSubscription: LiveValues<crate::types::BridgeMembersView> => crate::types::BridgeMembersView,
    converted by |value: crate::types::BridgeMembersView| value,
    built by people
}

pulled_read! {
    /// One person of the library, by member id: none once they have left.
    MemberSubscription: LiveValues<Option<crate::types::BridgeLibraryMember>> => Option<crate::types::BridgeLibraryMember>,
    converted by |value: Option<crate::types::BridgeLibraryMember>| value,
    built by person
}

pulled_read! {
    /// This device's open invites, each with what coven holds its work for,
    /// and the invites a sharing refusal ended, in the order they were made.
    InvitesSubscription: LiveValues<Vec<crate::types::BridgeInviteEntry>> => Vec<crate::types::BridgeInviteEntry>,
    converted by |value: Vec<crate::types::BridgeInviteEntry>| value,
    built by invites
}

pulled_read! {
    /// One of this device's open invites, or none.
    OpenInviteSubscription: LiveValues<Option<crate::types::BridgeInvite>> => Option<crate::types::BridgeInvite>,
    converted by |value: Option<crate::types::BridgeInvite>| value,
    built by open_invite
}

pulled_read! {
    /// The admin changes this device asked for, each until the person
    /// dismisses its outcome.
    AdminChangesSubscription: LiveValues<crate::types::BridgeAdminChanges> => crate::types::BridgeAdminChanges,
    converted by |value: crate::types::BridgeAdminChanges| value,
    built by admin_changes
}

pulled_read! {
    /// Where the pairing Add Device's sheet started is: waiting for a
    /// request, approved, ended, or forgotten once the sheet has ended it.
    AddDeviceStatusSubscription:
        LiveValues<Option<coven::AddDeviceStatus>> => crate::BridgeAddDeviceStatus,
    converted by crate::BridgeAddDeviceStatus::from_core,
    built by add_device_status
}

pulled_read! {
    /// How the library shows the ratings of its albums and of its tracks.
    RatingSystemsSubscription:
        LiveValues<bae_members::profiles::RatingSystemsSettings> => crate::types::BridgeRatingSystems,
    converted by crate::types::BridgeRatingSystems::from_core,
    built by rating_systems
}

pulled_read! {
    /// The library's name.
    LibraryNameSubscription: LiveValues<String> => String,
    converted by |name: String| name,
    built by library_name
}
