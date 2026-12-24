//! What removing a device leaves for the person to do at the provider.

use std::sync::Arc;

use bae_gpui_bae_kit::{BridgeDeviceCutOff, BridgeError, BridgeProviderSignOut};

use crate::Sync;

/// What removing a device, or confirming that it was cut off, leaves for the person to do. The
/// app's own alert asks about each step, and not the page that removed the device, so a removal
/// that ends after the person left that page still shows its step.
#[derive(Clone, Debug, PartialEq)]
pub enum DeviceCutOffStep {
    /// The step still to do in the provider. When this person's account holds the library's
    /// storage (`offers_cut_off`), they then confirm that they cut the device off.
    Provider { device: u64, instruction: BridgeProviderSignOut, offers_cut_off: bool },
    /// Confirming the cut-off changed nothing, for `reason`, which confirming again can get past.
    Retry { device: u64, reason: DeviceCutOffRefusal },
}

/// Why confirming a device's cut-off changed nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceCutOffRefusal {
    ProviderRequestRunning,
    DeviceNotGone,
}

/// Removes the device and returns the step that leaves, none when the provider needs none.
pub async fn remove_device_leaving_step(
    sync: Arc<impl Sync>,
    device: u64,
) -> Result<Option<DeviceCutOffStep>, BridgeError> {
    let removed = sync.remove_device(device).await?;
    Ok(removed.instruction.map(|instruction| DeviceCutOffStep::Provider {
        device,
        instruction,
        offers_cut_off: removed.offers_cut_off,
    }))
}

/// Tells the library that the device was cut off, and returns the step to try again when that
/// changed nothing.
pub async fn confirm_device_cut_off_leaving_step(
    sync: Arc<impl Sync>,
    device: u64,
) -> Result<Option<DeviceCutOffStep>, BridgeError> {
    let reason = match sync.confirm_device_cut_off(device).await? {
        BridgeDeviceCutOff::Confirmed => return Ok(None),
        BridgeDeviceCutOff::ProviderRequestRunning => DeviceCutOffRefusal::ProviderRequestRunning,
        BridgeDeviceCutOff::DeviceNotGone => DeviceCutOffRefusal::DeviceNotGone,
    };
    Ok(Some(DeviceCutOffStep::Retry { device, reason }))
}
