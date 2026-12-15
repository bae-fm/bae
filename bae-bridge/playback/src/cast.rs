//! Casting to a network receiver (Cast, UPnP, AirPlay): the picker's reads,
//! discovery, and starting and stopping a cast.

use std::sync::Arc;

use bae_bridge_shared::{BridgeCastTranscodeFormat, BridgeError};

use crate::reads::cast as reads;
use crate::screens;
use crate::{BridgeBrowsingFor, BridgePlayback};

#[uniffi::export]
impl BridgePlayback {
    /// Whether the cast picker lists nothing now, then each time that
    /// changes.
    pub fn subscribe_cast_picker_lists_nothing(
        &self,
    ) -> Arc<screens::CastPickerListsNothingSubscription> {
        let query = reads::subscribe_empty(self.library.store());
        screens::cast_picker_lists_nothing(
            self.library.manager().values_until_closed(query),
            self.runtime.clone(),
        )
    }

    /// The receivers the cast picker lists, the cast-to receiver first, then
    /// the rest by name: the first list at once, then one after
    /// each change discovery finds or playback moving to or off a receiver.
    pub fn subscribe_cast_receivers(&self) -> Arc<screens::CastReceiversSubscription> {
        let query = reads::subscribe(self.library.store());
        screens::cast_receivers(
            self.library.manager().values_until_closed(query),
            self.runtime.clone(),
        )
    }
}

forward! { BridgePlayback: async this => {
    /// Whether casting is available at all. Turning it off stops discovery and
    /// disconnects any session in flight; the config subscription then hides the
    /// Cast control — no app keeps its own copy.
    fn set_cast_enabled(enabled: bool) -> () {
        Ok(this.library.preferences().set_cast_enabled(enabled).await?)
    }

    /// What a track a Cast or UPnP device can't be served as stored is
    /// converted to. Applies from the next track loaded onto the device.
    fn set_cast_transcode_format(format: BridgeCastTranscodeFormat) -> () {
        Ok(this.library.preferences().set_cast_transcode_format(format.into_core()).await?)
    }

    /// Cast playback to the device with `device_id`. An AirPlay receiver
    /// that wants a PIN or a password gets the code the person enters into
    /// `prompt`'s sheet. A cast called off while it connects, by stopping
    /// casting, turning it off, another cast or the app cancelling this
    /// call, ends as a cancellation, which no surface shows, and closes a
    /// sheet still open.
    fn cast_to(device_id: String, prompt: Box<dyn crate::AirPlayCodePromptCallback>) -> () {
        use bae_playback::renderer::CastStartError;

        let prompt = Arc::new(crate::airplay_prompt::NativeCodePrompt::new(
            prompt,
            this.diagnostics.clone(),
        ));
        this.library.cast_output().cast_to(&device_id, prompt).await.map_err(|error| match error {
            CastStartError::CalledOff => BridgeError::Cancelled,
            CastStartError::Failed(error) => {
                BridgeError::categorized(error.category.clone(), error)
            }
        })
    }
} }

forward! { BridgePlayback: sync this => {
    /// Browse for receivers for `asker` (call when it opens).
    fn start_cast_discovery(asker: BridgeBrowsingFor) {
        this.library.cast_output().start_discovery(asker.into_core());
    }

    /// `asker` no longer needs receivers (call when it closes).
    fn stop_cast_discovery(asker: BridgeBrowsingFor) {
        this.library.cast_output().stop_discovery(asker.into_core());
    }

    /// Stop casting and return playback to local output.
    fn stop_casting() {
        this.library.cast_output().stop_casting();
    }
} }
