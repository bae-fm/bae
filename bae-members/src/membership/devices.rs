//! A person's devices and the people they invite: pairing a new device, the
//! restore code that adds it, removing a device and confirming it cut off,
//! and cancelling an invite.

use super::*;
use crate::membership::adding_device::AddingDevice;
use crate::membership::restore_code::{grouped, RestoreCodeShare};

/// How often this device checks while a screen waits on another device: a
/// join's waiting screen for its approval, and Add Device's sheet for the new
/// device. A quiet check is two requests: about 24 a minute, only while the
/// screen shows.
pub const WAITING_SCREEN_CHECK_INTERVAL: std::time::Duration = std::time::Duration::from_secs(5);

/// Why an operation on a person's devices failed: the store's read, or the
/// sync coven runs for it.
#[derive(Debug, thiserror::Error)]
pub enum DeviceError {
    #[error(transparent)]
    Database(#[from] DbError),
    #[error(transparent)]
    Sync(#[from] coven::SyncError),
}

/// What removing a device left to do.
#[derive(Debug)]
pub struct DeviceRemoval {
    /// The step at the provider, when there is one.
    pub instruction: Option<coven::ProviderSignOut>,
    /// Whether the person may confirm they cut the device off.
    pub offers_cut_off: bool,
}

/// How confirming a device cut off ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceCutOff {
    /// This device takes back the accounts the removed device's shares named.
    Confirmed,
    /// A provider request to one of those accounts runs; nothing changed.
    ProviderRequestRunning,
    /// The device's removal hasn't reached this device's history yet, or it
    /// was never removed; nothing changed, and after the next sync it may work.
    DeviceNotGone,
}

/// A request running, and a device the history doesn't have gone yet, are the
/// refusals that ask the person to try again; the others can't succeed.
fn device_cut_off(result: Result<(), coven::SyncError>) -> Result<DeviceCutOff, coven::SyncError> {
    match result {
        Ok(()) => Ok(DeviceCutOff::Confirmed),
        Err(coven::SyncError::Database(coven::DbError::ProviderRequestRunning)) => {
            Ok(DeviceCutOff::ProviderRequestRunning)
        }
        Err(coven::SyncError::CutOffRefused(coven::CutOffRefusal::DeviceNotGone)) => {
            Ok(DeviceCutOff::DeviceNotGone)
        }
        Err(error) => Err(error),
    }
}

// Whether `:device` is a device of this device's own person that can sync.
coven::read!(
    OwnsDevice(device: coven::DeviceId) { owned: bool },
    r#"
    SELECT EXISTS (SELECT 1 FROM coven_devices AS d
                   JOIN coven_members AS m ON m.member = d.member
                   WHERE m.is_self AND NOT m.removed AND d.device = :device
                     AND d.state = 'active') AS owned
"#
);

impl Membership {
    /// This person's restore code, for the QR code and to type, for their own
    /// new device.
    pub async fn generate_restore_code(&self) -> Result<RestoreCodeShare, coven::SyncError> {
        let code = self.store.generate_restore_code().await?;
        Ok(RestoreCodeShare::new(code.clone(), code))
    }

    /// Replace this person's keys, as another of their devices does, and return
    /// the restore code that carries the new ones. Only a debug build has the
    /// call, for an app's test.
    #[cfg(debug_assertions)]
    pub async fn replace_member_keys(&self) -> Result<String, coven::SyncError> {
        let code = self.store.replace_member_keys().await?;
        Ok(code.as_str().to_string())
    }

    /// Start a pairing for Add Device's sheet: its id and the codes to show,
    /// the code to type grouped in fours.
    pub async fn add_device(&self) -> Result<AddingDevice, coven::SyncError> {
        let added = self.store.add_device().await?;
        Ok(AddingDevice { id: added.id, code: grouped(&added.shared_code), qr_text: added.qr_code })
    }

    /// Where the pairing `pairing` is, until Add Device's sheet closes. While
    /// the status is followed, this device syncs every 5 seconds instead of
    /// every 30, so the sheet hears of the new device's request soon after it
    /// is sent.
    pub fn follow_add_device(
        &self,
        pairing: coven::AddDeviceId,
    ) -> coven::LiveQuery<Option<coven::AddDeviceStatus>, coven::CovenError> {
        let sync_often = self.store.sync_often(WAITING_SCREEN_CHECK_INTERVAL);
        self.store.follow_add_device(pairing).process(move |status| {
            // The subscription owns the request; dropping it ends the request.
            let _sync_often = &sync_often;
            Ok(status)
        })
    }

    pub async fn approve_add_device(
        &self,
        request: &coven::AddDeviceRequest,
    ) -> Result<(), coven::SyncError> {
        self.store.approve_add_device(request).await
    }

    pub async fn decline_add_device(
        &self,
        request: &coven::AddDeviceRequest,
    ) -> Result<(), coven::SyncError> {
        self.store.decline_add_device(request).await
    }

    pub async fn end_add_device(
        &self,
        pairing: coven::AddDeviceId,
    ) -> Result<(), coven::SyncError> {
        self.store.end_add_device(pairing).await
    }

    /// A request for this device to sync every 5 seconds instead of every 30,
    /// held for as long as an invite's screen shows, so the screen hears of
    /// the invite's person soon after their request is sent. Dropping the
    /// guard ends the request.
    pub fn hold_invite_screen_sync(&self) -> coven::SyncOftenGuard {
        self.store.sync_often(WAITING_SCREEN_CHECK_INTERVAL)
    }

    /// Remove a device. When it is one of this person's own and their account
    /// holds the library's storage, the answer offers the cut-off (coven
    /// §20.9), decided here before anything is removed: a failed read fails the
    /// removal, changing nothing, and the person retries it.
    pub async fn remove_device_offering_cut_off(
        &self,
        device: coven::DeviceId,
    ) -> Result<DeviceRemoval, DeviceError> {
        let own = self.store.read_row(OwnsDeviceParams { device }).await?.owned;
        let holds_store = own && self.store.holds_store().await?;
        let instruction = self.remove_device(device).await?;
        Ok(DeviceRemoval { offers_cut_off: holds_store && instruction.is_some(), instruction })
    }

    /// The person did the provider step for a device they removed, so
    /// nothing it sent can land any more (coven §14.2). While a provider
    /// request to one of the accounts it shared runs, nothing changes and
    /// the person confirms again once it ends.
    pub async fn confirm_device_cut_off(
        &self,
        device: coven::DeviceId,
    ) -> Result<DeviceCutOff, coven::SyncError> {
        device_cut_off(self.store.confirm_device_cut_off(device).await)
    }

    /// Cancel an invite and take back its access. Once approval of its
    /// person has begun, the invite can't be cancelled (§5.6): that refusal
    /// is [`coven::SyncError::InvitationChanged`].
    pub async fn cancel_invite(&self, invite: &coven::InviteId) -> Result<(), coven::SyncError> {
        self.store.cancel_invite(invite).await
    }
}

#[cfg(test)]
#[path = "devices_tests.rs"]
mod tests;
