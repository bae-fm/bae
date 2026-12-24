use bae_gpui_bae_kit::{
    BridgeListedCastReceiver, BridgePlaybackErrorReason, BridgePlaybackTimeline,
    BridgePlaybackValueState, BridgePlaybackValues, BridgePreviewState, BridgeRemotePlayback,
};

use crate::session_read::SessionRead;

/// The receivers core lists, where its playback values say playback is, the preview, and the
/// lines of what plays.
pub(super) struct FakeReceivers {
    pub(super) listed: SessionRead<Vec<BridgeListedCastReceiver>>,
    pub(super) lists_nothing: SessionRead<bool>,
    pub(super) values: SessionRead<BridgePlaybackValues>,
    pub(super) preview: SessionRead<BridgePreviewState>,
    pub(super) timeline: SessionRead<BridgePlaybackTimeline>,
}

impl Default for FakeReceivers {
    fn default() -> Self {
        Self {
            listed: SessionRead::new(Ok(Vec::new())),
            lists_nothing: SessionRead::new(Ok(true)),
            values: SessionRead::new(Ok(BridgePlaybackValues {
                state: BridgePlaybackValueState::Stopped,
                volume: 1.,
                is_muted: false,
                remote: BridgeRemotePlayback::Local,
                failure: None,
            })),
            preview: SessionRead::new(Ok(BridgePreviewState::Idle)),
            timeline: SessionRead::new(Ok(BridgePlaybackTimeline { library: None, preview: None })),
        }
    }
}

impl FakeReceivers {
    /// Lists `receivers`, playback on the one that is marked as cast to.
    pub(super) fn publish(&mut self, receivers: Vec<BridgeListedCastReceiver>) {
        let remote = receivers
            .iter()
            .find(|listed| listed.is_casting)
            .map_or(BridgeRemotePlayback::Local, |listed| BridgeRemotePlayback::On {
                device: listed.receiver.clone(),
            });
        self.change_values(|values| values.remote = remote);
        self.lists_nothing.publish(receivers.is_empty());
        self.listed.publish(receivers);
    }

    /// Has core say the preview is in `state`.
    pub(super) fn set_preview(&mut self, state: BridgePreviewState) {
        self.preview.publish(state);
    }

    /// Has core say the lines of what plays and previews are `timeline`.
    pub(super) fn set_timeline(&mut self, timeline: BridgePlaybackTimeline) {
        self.timeline.publish(timeline);
    }

    /// Has core say playback failed for `failure`, or that no failure is left.
    pub(super) fn set_failure(&mut self, failure: Option<BridgePlaybackErrorReason>) {
        self.change_values(|values| values.failure = failure);
    }

    /// Has core say the volume is `volume`.
    pub(super) fn set_volume(&mut self, volume: f32) {
        self.change_values(|values| values.volume = volume);
    }

    /// Has playback be in `state`, on whatever it plays on.
    pub(super) fn set_state(&mut self, state: BridgePlaybackValueState) {
        self.change_values(|values| values.state = state);
    }

    fn change_values(&mut self, edit: impl FnOnce(&mut BridgePlaybackValues)) {
        let changed = self.values.change(|values| {
            edit(values);
            Ok(())
        });
        changed.expect("the fake's playback values never fail to read");
    }
}
