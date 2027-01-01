//! A library's release files as a reader of their bytes sees them: the stream
//! of one, and the other device that alone holds one that this device can't
//! read.

use crate::live_results::LiveResults;
use crate::network::WayToStorage;
use crate::{DbError, FileStream, FormerDeviceState, Store};

/// The other device a file is on, as coven's registration of it reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OtherDevice {
    /// A device of the library, by its name.
    Active { name: String },
    /// A device that lost access to the library, by its name: removed, or
    /// replaced when it was reset. Its files stay on it, and no device can
    /// move them to the cloud any more.
    Former { name: String, state: FormerDeviceState },
}

impl OtherDevice {
    /// The device named `name` that coven registers in `state`.
    pub fn of(name: String, state: coven::DeviceState) -> Self {
        match FormerDeviceState::of(state) {
            Some(state) => Self::Former { name, state },
            None => Self::Active { name },
        }
    }

    /// Another device named `name`, as coven's registration `state` of it
    /// reads: removed when its registration says so or its person was removed
    /// from the library (`member_removed`), replaced when it was reset.
    pub fn registered(name: String, state: coven::DeviceState, member_removed: bool) -> Self {
        match Self::of(name, state) {
            Self::Active { name } if member_removed => {
                Self::Former { name, state: FormerDeviceState::Removed }
            }
            device => device,
        }
    }

    /// The device's name.
    pub fn name(&self) -> &str {
        match self {
            Self::Active { name } | Self::Former { name, .. } => name,
        }
    }

    /// coven's state of the device.
    pub fn state(&self) -> coven::DeviceState {
        match self {
            Self::Active { .. } => coven::DeviceState::Active,
            Self::Former { state, .. } => state.device_state(),
        }
    }
}

/// Why bae could not name the device that a failed read of a release file
/// said holds the file.
#[derive(Debug, thiserror::Error)]
pub enum OtherDeviceError {
    /// The read named this device as the only one that holds the file. coven
    /// keeps the bytes of this device's files here while their record exists
    /// (coven 17.3), so a read that names this device is a bug in coven.
    #[error("the read named this device, {0:?}, as the only one that holds the file")]
    ThisDevice(coven::DeviceId),
    #[error(transparent)]
    Database(#[from] DbError),
}

// The device `device` as coven registers it: its name, its state, whether a
// member removed its person from the library, and whether it is this device.
coven::read!(
    OtherDeviceRegistration(device: coven::DeviceId) {
        state: coven::DeviceState,
        removed: bool,
        is_self: bool,
    },
    r#"
    SELECT registered.name, registered.state, member.removed, registered.is_self
    FROM coven_devices AS registered
    JOIN coven_members AS member ON member.member = registered.member
    WHERE registered.device = :device
"#
);

impl Store {
    /// The device `device` that a read of a release file named as the only
    /// one that holds the file (`coven::FileReadError::DeviceOnly`), with its
    /// name and state from coven's registration of it in `coven_devices`.
    pub async fn registered_other_device(
        &self,
        device: coven::DeviceId,
    ) -> Result<OtherDevice, OtherDeviceError> {
        let OtherDeviceRegistrationRow { name, state, removed: member_removed, is_self } =
            self.read_row(OtherDeviceRegistrationParams { device }).await?;
        if is_self {
            return Err(OtherDeviceError::ThisDevice(device));
        }
        Ok(OtherDevice::registered(name, state, member_removed))
    }
}

/// What a reader of a library's release files asks of the library that owns
/// them: a file's stream, the name of the device that alone holds a file
/// this device can't read, and the way to storage with the library's clock,
/// by which a reader that lost its connection asks again. The library's records
/// implement it, and a reader holds only this, never the store.
#[async_trait::async_trait]
pub trait ReleaseFileSource: Send + Sync {
    /// The stream of the release file whose row references the coven file
    /// `file`, which holds one place of `lease` until it drops.
    async fn open(
        &self,
        file: coven::FileId,
        lease: &coven::FileLease,
    ) -> Result<FileStream, DbError>;

    /// The device `device` that a read of a release file named as the only
    /// one that holds the file.
    async fn other_device(&self, device: coven::DeviceId) -> Result<OtherDevice, OtherDeviceError>;

    /// Follow what coven says of the way to the library's storage.
    fn way_to_storage(&self) -> LiveResults<coven::LiveQuery<WayToStorage, DbError>>;

    /// Tell coven that the person needs what the library's storage has now, so
    /// that it tries a computer that keeps the library and doesn't answer at
    /// once.
    fn storage_needed(&self);

    /// The library's clock.
    fn clock(&self) -> coven::ClockRef;
}

#[cfg(test)]
#[path = "release_files_tests.rs"]
mod tests;
