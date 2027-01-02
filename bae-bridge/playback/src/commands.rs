//! The calls that change what plays: the plays, the transport, the preview
//! player and the queue's lanes.

use std::sync::Arc;

use bae_bridge_shared::track_lists::{picked_tracks, PickList, PickedTracksError};
use bae_bridge_shared::{
    BridgeError, BridgeErrorCategory, BridgePlayOutcome, BridgePreviewTarget, BridgeTrackList,
};
use bae_playback::tables::TracksStart;
use bae_playback::{QueueEntryId, QueueGap};

use crate::{BridgePlayback, BridgeQueueGap, BridgeRepeatMode};

forward! { BridgePlayback: save this => {
    /// Play a release from `start_track_id`, or from its first track, or
    /// shuffled.
    fn play_release(
        release_id: String,
        start_track_id: Option<String>,
        shuffle: bool,
    ) -> BridgePlayOutcome {
        let played =
            this.library.playback().play_release(release_id, start_track_id, shuffle).await?;
        Ok(BridgePlayOutcome::from_core(played))
    }

    /// Play several releases one after another, in the order given.
    fn play_releases(release_ids: Vec<String>) -> BridgePlayOutcome {
        let played = this.library.playback().play_releases(release_ids).await?;
        Ok(BridgePlayOutcome::from_core(played))
    }

    /// Play `track_ids` in that order, from the one at `start_index`.
    fn play_tracks(track_ids: Vec<String>, start_index: u32) -> BridgePlayOutcome {
        let start = TracksStart::Index(start_index as usize);
        let played = this.library.playback().play_tracks(track_ids, start).await?;
        Ok(BridgePlayOutcome::from_core(played))
    }

    /// Play the tracks a person picked in `list`, in the order the list shows
    /// them, from the first the library holds. The answer says nothing of
    /// picks the library lacks.
    fn play_picked_tracks(list: BridgeTrackList, track_ids: Vec<String>) -> BridgePlayOutcome {
        let tracks = picked_tracks(&this.library, PickList::from_bridge(list)?, track_ids)
            .await
            .map_err(PickedTracksError::<bae_playback::PlayError>::Order)?;
        let played = this.library.playback().play_tracks(tracks, TracksStart::Index(0)).await?;
        Ok(BridgePlayOutcome::from_core(played))
    }

    /// Play the whole library in a new shuffle.
    fn play_library_shuffled() -> BridgePlayOutcome {
        let played = this.library.playback().play_library_shuffled().await?;
        Ok(BridgePlayOutcome::from_core(played))
    }

    /// The person dismissed the failure notice: delete the `playback_failure`
    /// row, so the notice shows again only for a later failure.
    fn dismiss_playback_failure() -> () {
        Ok(bae_playback::tables::dismiss_playback_failure(this.library.store()).await?)
    }
} }

forward! { BridgePlayback: sync this => {
    fn pause() {
        this.library.playback().pause();
    }

    fn resume() {
        this.library.playback().resume();
    }

    /// Stop a running side-pause countdown and stay paused at the boundary —
    /// the prompt's Close. Play still starts the next side.
    fn cancel_side_pause_countdown() {
        this.library.playback().cancel_side_pause_countdown();
    }

    fn stop() {
        this.library.playback().stop();
    }

    fn next_track() {
        this.library.playback().next();
    }

    fn previous_track() {
        this.library.playback().previous();
    }

    fn seek_by_ratio(ratio: f64) {
        this.library.playback().seek_by_ratio(ratio);
    }

    fn set_volume_live(volume: f32) {
        this.library.playback().set_volume_live(volume);
    }

    /// End a drag of the volume slider that has no drop, as when the system
    /// takes the gesture away: playback goes back to the volume and mute it
    /// has in the library.
    fn cancel_volume_drag() {
        this.library.playback().cancel_volume_drag();
    }

    /// Tell core the time zone this device is in, which each play that begins
    /// afterwards takes its day in. The app hands it right after it opens the
    /// library; until then plays take their UTC day.
    fn set_local_time_zone(zone: Box<dyn crate::BridgeLocalTimeZone>) {
        this.library.playback().set_local_zone(Arc::new(
            crate::local_time_zone::HostZone::new(zone, this.diagnostics.clone()),
        ));
    }

    fn preview_play(target: BridgePreviewTarget) -> Result<(), BridgeError> {
        this.library.playback().preview_play(target.into_core()?);
        Ok(())
    }

    fn preview_stop() {
        this.library.playback().preview_stop();
    }

    /// Pause the active preview, or play it on; a preview already so stays so.
    fn preview_set_paused(paused: bool) {
        this.library.playback().preview_set_paused(paused);
    }

    fn preview_seek_by_ratio(ratio: f64) {
        this.library.playback().preview_seek_by_ratio(ratio);
    }
} }

#[uniffi::export(async_runtime = "tokio")]
impl BridgePlayback {
    /// Move the entry `entry_id` to `gap` among its lane's rows as the screens
    /// show them (for the context lane, the rows after its playing track):
    /// before the entry below the gap; when that one has left those rows,
    /// after the entry above it; and when both have, first. Answers the place
    /// the entry had among those rows, none when nothing moved: it has left its
    /// lane, playback has reached it, or the gap names it. The call returns
    /// once the app has taken the lane's list with the new order.
    ///
    /// The move is sent before the call first waits, so moves sent one after
    /// another, as a drag sends its steps, reach the queue in that order.
    pub async fn reorder_entry(
        self: Arc<Self>,
        entry_id: String,
        gap: BridgeQueueGap,
    ) -> Result<Option<u64>, BridgeError> {
        let entry_id = parsed_queue_entry_id(&entry_id)?;
        let answer = self.library.playback().reorder_entry(entry_id, parsed_queue_gap(&gap)?);
        self.runtime
            .clone()
            .save("BridgePlayback.reorder_entry", move || async move { Ok(answer.await?) })
            .await
    }

    /// Add tracks to the end of Up Next, and return how many tracks it added,
    /// so the screen that called it can show that number. `add_to_queue` sends
    /// the command before it first waits, so commands sent one after another
    /// reach the queue in that order.
    pub async fn add_to_queue(self: Arc<Self>, track_ids: Vec<String>) -> Result<u32, BridgeError> {
        let answer = self.library.playback().add_to_queue(track_ids);
        self.runtime
            .clone()
            .save("BridgePlayback.add_to_queue", move || async move { Ok(answer.await? as u32) })
            .await
    }

    /// Add the tracks a person picked in `list` to the end of Up Next, in the
    /// order the list shows them, and return how many tracks it added.
    pub async fn add_picked_to_queue(
        self: Arc<Self>,
        list: BridgeTrackList,
        track_ids: Vec<String>,
    ) -> Result<u32, BridgeError> {
        self.runtime
            .clone()
            .save("BridgePlayback.add_picked_to_queue", move || async move {
                let tracks = picked_tracks(&self.library, PickList::from_bridge(list)?, track_ids)
                    .await
                    .map_err(PickedTracksError::<bae_playback::QueueEditError>::Order)?;
                Ok(self.library.playback().add_to_queue(tracks).await? as u32)
            })
            .await
    }

    /// Add tracks to the front of Up Next, and return how many tracks it
    /// added.
    pub async fn add_next(self: Arc<Self>, track_ids: Vec<String>) -> Result<u32, BridgeError> {
        let answer = self.library.playback().add_next(track_ids);
        self.runtime
            .clone()
            .save("BridgePlayback.add_next", move || async move { Ok(answer.await? as u32) })
            .await
    }

    /// Add the tracks a person picked in `list` to the front of Up Next, in
    /// the order the list shows them, and return how many tracks it added.
    pub async fn add_picked_next(
        self: Arc<Self>,
        list: BridgeTrackList,
        track_ids: Vec<String>,
    ) -> Result<u32, BridgeError> {
        self.runtime
            .clone()
            .save("BridgePlayback.add_picked_next", move || async move {
                let tracks = picked_tracks(&self.library, PickList::from_bridge(list)?, track_ids)
                    .await
                    .map_err(PickedTracksError::<bae_playback::QueueEditError>::Order)?;
                Ok(self.library.playback().add_next(tracks).await? as u32)
            })
            .await
    }

    /// Add a release's tracks to the end of Up Next, and return how many
    /// tracks it added.
    pub async fn add_release_to_queue(
        self: Arc<Self>,
        release_id: String,
    ) -> Result<u32, BridgeError> {
        let answer = self.library.playback().add_release_to_queue(release_id);
        self.runtime
            .clone()
            .save(
                "BridgePlayback.add_release_to_queue",
                move || async move { Ok(answer.await? as u32) },
            )
            .await
    }

    /// Add a release's tracks to the front of Up Next, and return how many
    /// tracks it added.
    pub async fn add_release_next(self: Arc<Self>, release_id: String) -> Result<u32, BridgeError> {
        let answer = self.library.playback().add_release_next(release_id);
        self.runtime
            .clone()
            .save(
                "BridgePlayback.add_release_next",
                move || async move { Ok(answer.await? as u32) },
            )
            .await
    }

    /// Insert tracks into Up Next before the entry at `index`, and return how
    /// many tracks it added.
    pub async fn insert_in_queue(
        self: Arc<Self>,
        track_ids: Vec<String>,
        index: u32,
    ) -> Result<u32, BridgeError> {
        let answer = self.library.playback().insert_in_queue(track_ids, index as usize);
        self.runtime
            .clone()
            .save("BridgePlayback.insert_in_queue", move || async move { Ok(answer.await? as u32) })
            .await
    }

    /// Set the volume a slider's drag ends on, answering once playback has
    /// stored it and the app has taken the reads that show it, so the slider
    /// can hold the dragged level until then.
    pub async fn set_volume(self: Arc<Self>, volume: f32) -> Result<(), BridgeError> {
        let answer = self.library.playback().set_volume(volume);
        self.runtime
            .clone()
            .save("BridgePlayback.set_volume", move || async move { Ok(answer.await?) })
            .await
    }

    /// Mute or unmute playback, answering once the library has it and the app
    /// has taken the reads that show it.
    pub async fn set_muted(self: Arc<Self>, muted: bool) -> Result<(), BridgeError> {
        let answer = self.library.playback().set_muted(muted);
        self.runtime
            .clone()
            .save("BridgePlayback.set_muted", move || async move { Ok(answer.await?) })
            .await
    }

    /// Set how the queue repeats, answering once it is set.
    pub async fn set_repeat_mode(
        self: Arc<Self>,
        mode: BridgeRepeatMode,
    ) -> Result<(), BridgeError> {
        let answer = self.library.playback().set_repeat_mode(mode.into_core());
        self.runtime
            .clone()
            .save("BridgePlayback.set_repeat_mode", move || async move { Ok(answer.await?) })
            .await
    }

    /// Shuffle the context lane or put it back in order, answering once it is
    /// done.
    pub async fn set_shuffle(self: Arc<Self>, on: bool) -> Result<(), BridgeError> {
        let answer = self.library.playback().set_shuffle(on);
        self.runtime
            .clone()
            .save("BridgePlayback.set_shuffle", move || async move { Ok(answer.await?) })
            .await
    }

    /// Remove the queue entry `entry_id`. An entry no longer queued is already
    /// gone, and the screen shows the queue as it now is.
    ///
    /// The command is sent before the call first waits, so commands sent one
    /// after another reach the queue in that order.
    pub async fn remove_entry(self: Arc<Self>, entry_id: String) -> Result<(), BridgeError> {
        let entry_id = parsed_queue_entry_id(&entry_id)?;
        let answer = self.library.playback().remove_entry(entry_id);
        self.runtime
            .clone()
            .save("BridgePlayback.remove_entry", move || async move { Ok(answer.await?) })
            .await
    }

    /// Skip to the queue entry `entry_id`, answering once its track is
    /// loading. An entry no longer queued is not skipped to, and the screen
    /// shows the queue as it now is.
    pub async fn skip_to_entry(self: Arc<Self>, entry_id: String) -> Result<(), BridgeError> {
        let entry_id = parsed_queue_entry_id(&entry_id)?;
        let answer = self.library.playback().skip_to_entry(entry_id);
        self.runtime
            .clone()
            .save("BridgePlayback.skip_to_entry", move || async move { Ok(answer.await?) })
            .await
    }

    /// Empty Up Next, the manual lane, leaving the playing context.
    pub async fn clear_up_next(self: Arc<Self>) -> Result<(), BridgeError> {
        let answer = self.library.playback().clear_up_next();
        self.runtime
            .clone()
            .save("BridgePlayback.clear_up_next", move || async move { Ok(answer.await?) })
            .await
    }

    /// Drop the context lane; the playing track keeps playing.
    pub async fn clear_playing_from(self: Arc<Self>) -> Result<(), BridgeError> {
        let answer = self.library.playback().clear_playing_from();
        self.runtime
            .clone()
            .save("BridgePlayback.clear_playing_from", move || async move { Ok(answer.await?) })
            .await
    }
}

/// Playback-state persistence, deliberately **not** `cancellable`: dropping
/// the future partway leaves the queue, current track, and position unwritten,
/// so the next cold launch restores stale state. Closing the library saves it
/// and stops playback.
#[uniffi::export(async_runtime = "tokio")]
impl BridgePlayback {
    /// Persist the current playback state without stopping playback. Mobile
    /// calls this when the app is backgrounded so the queue, current track, and
    /// position survive a later cold launch — closing the library would stop
    /// the background audio. No control waits for this call, and the system
    /// may stop the process first, so it waits for no screen read.
    pub async fn save_playback_state(self: Arc<Self>) -> Result<(), BridgeError> {
        self.runtime
            .clone()
            .run("BridgePlayback.save_playback_state", move || async move {
                use bae_playback::SaveStateError;
                self.library.playback().save_state().await.map_err(|error| match error {
                    SaveStateError::Write(error) => BridgeError::from(error),
                    SaveStateError::Stopped(_) => {
                        BridgeError::categorized(bae_diagnostics::UiErrorCategory::Internal, &error)
                    }
                })
            })
            .await
    }
}

/// `gap` with its entries as the queue's ids.
fn parsed_queue_gap(gap: &BridgeQueueGap) -> Result<QueueGap, BridgeError> {
    Ok(match gap {
        BridgeQueueGap::Above { entry_id } => QueueGap::Above(parsed_queue_entry_id(entry_id)?),
        BridgeQueueGap::Below { entry_id } => QueueGap::Below(parsed_queue_entry_id(entry_id)?),
        BridgeQueueGap::Between { above, below } => QueueGap::Between {
            above: parsed_queue_entry_id(above)?,
            below: parsed_queue_entry_id(below)?,
        },
    })
}

/// `entry_id` as the queue's id, or why it isn't one the queue hands out: a
/// bug of the screen that sent it.
fn parsed_queue_entry_id(entry_id: &str) -> Result<QueueEntryId, BridgeError> {
    entry_id.parse().map_err(|e| {
        BridgeError::diagnostic(
            BridgeErrorCategory::Internal,
            format!("queue entry id {entry_id:?} is not one the queue hands out: {e}"),
        )
    })
}
