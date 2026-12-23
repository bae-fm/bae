use bae_bridge_playback::{BridgeCastReceiver, BridgeListedCastReceiver, BridgeRemotePlayback};
use gpui::{App, AppContext, Entity};

use crate::playback_store::write;

/// Cast state for the playback surfaces: where playback is going (this device, a renderer, or back
/// here after a renderer's link was lost) and the receivers the picker lists. Retained playback
/// values drive the status, including receiver-side ends; the receivers' value stream drives the
/// list, the one cast to first, and its own read says whether it lists nothing. Each is an entity
/// of its own, which a view observes.
#[derive(Clone)]
pub struct CastStore {
    status: Entity<BridgeRemotePlayback>,
    receivers: Entity<Vec<BridgeListedCastReceiver>>,
    lists_nothing: Entity<bool>,
}

impl CastStore {
    pub fn new(cx: &mut App) -> Self {
        Self {
            status: cx.new(|_| BridgeRemotePlayback::Local),
            receivers: cx.new(|_| Vec::new()),
            lists_nothing: cx.new(|_| true),
        }
    }

    pub fn status(&self) -> &Entity<BridgeRemotePlayback> {
        &self.status
    }

    pub fn receivers(&self) -> &Entity<Vec<BridgeListedCastReceiver>> {
        &self.receivers
    }

    /// Whether the picker lists nothing, which its own read answers. The apps show a spinner while
    /// it does, before the first answer too.
    pub fn lists_nothing(&self) -> &Entity<bool> {
        &self.lists_nothing
    }

    /// The device playback is on, else `None`.
    pub fn casting_device<'a>(&self, cx: &'a App) -> Option<&'a BridgeCastReceiver> {
        match self.status.read(cx) {
            BridgeRemotePlayback::On { device } => Some(device),
            _ => None,
        }
    }

    /// The name of the receiver playback is on when it takes no volume from bae, else `None`: the
    /// volume controls then give way to a line saying where the volume is set.
    pub fn receiver_without_volume<'a>(&self, cx: &'a App) -> Option<&'a str> {
        let device = self.casting_device(cx)?;
        (!device.takes_volume).then_some(device.name.as_str())
    }

    /// The casting device's name, for the cast button's active state and the "Casting to …" row.
    pub fn casting_device_name<'a>(&self, cx: &'a App) -> Option<&'a str> {
        Some(&self.casting_device(cx)?.name)
    }

    /// The device that stopped playing when its link was lost, with core's reason.
    pub fn ended_failure<'a>(&self, cx: &'a App) -> Option<(&'a BridgeCastReceiver, &'a str)> {
        match self.status.read(cx) {
            BridgeRemotePlayback::Ended { device, detail } => Some((device, detail)),
            _ => None,
        }
    }

    /// Apply the retained playback value.
    pub fn apply_status(&self, remote: BridgeRemotePlayback, cx: &mut App) {
        write(&self.status, remote, cx);
    }

    pub(crate) fn set_receivers(&self, receivers: Vec<BridgeListedCastReceiver>, cx: &mut App) {
        write(&self.receivers, receivers, cx);
    }

    pub(crate) fn set_lists_nothing(&self, lists_nothing: bool, cx: &mut App) {
        write(&self.lists_nothing, lists_nothing, cx);
    }
}
