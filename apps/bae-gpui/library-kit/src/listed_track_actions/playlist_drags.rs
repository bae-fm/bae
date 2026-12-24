//! The drags a playlist takes and starts.

use std::{cell::Cell, rc::Rc};

use bae_gpui_bae_kit_services::{LibraryCalls, LibrarySessionHandle};
use bae_gpui_services::{
    drag_payload::PlaylistEntryDragPayload, outputs::OutputCalls, track_save::TrackSave,
};

use super::ListedTrackActions;
use crate::{Dropped, DroppedTracks};

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave>
    ListedTrackActions<H, C, E>
{
    /// The drag of the entry `position_id` of the playlist `playlist_id`,
    /// whose number there `number` follows.
    pub fn entry_drag(
        &self,
        playlist_id: String,
        position_id: String,
        number: Rc<Cell<u64>>,
    ) -> PlaylistEntryDragPayload {
        PlaylistEntryDragPayload::new(&self.parts.drag, playlist_id, position_id, number)
    }

    /// Whether `drag` began in the open library.
    pub fn takes_entry(&self, drag: &PlaylistEntryDragPayload) -> bool {
        drag.began_in(&self.parts.drag)
    }

    /// The tracks a drop names.
    pub fn dropped_tracks(&self, dropped: &Dropped) -> DroppedTracks {
        dropped.tracks(&self.parts.drag, &self.parts.library)
    }
}
