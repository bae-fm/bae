use std::{future::Future, num::NonZeroU32};

use bae_bridge_playback::BridgeQueueLane;
use bae_bridge_shared::BridgeTrackList;
use bae_gpui_bae_kit::{AppHandle, BridgeError};

use crate::Library;

#[derive(Debug)]
pub enum QueueAdd {
    ToEnd(Vec<String>),
    Next(Vec<String>),
    PickedToEnd { list: BridgeTrackList, tracks: Vec<String> },
    PickedNext { list: BridgeTrackList, tracks: Vec<String> },
    Insert { tracks: Vec<String>, index: u32 },
}

#[derive(Debug)]
pub enum QueueEdit {
    Remove(String),
    SkipTo(String),
    Clear(BridgeQueueLane),
}

pub trait QueueCommands {
    fn add_to_queue(
        &self,
        add: QueueAdd,
    ) -> impl Future<Output = Result<Option<NonZeroU32>, BridgeError>>;
    fn edit_queue(&self, command: QueueEdit) -> impl Future<Output = Result<(), BridgeError>>;
    fn reorder_entry(
        &self,
        entry: String,
        lane: BridgeQueueLane,
        position: u64,
    ) -> impl Future<Output = Result<bool, BridgeError>>;
}

impl QueueCommands for Library<AppHandle> {
    async fn add_to_queue(&self, add: QueueAdd) -> Result<Option<NonZeroU32>, BridgeError> {
        let playback = self.handle.playback();
        let added = match add {
            QueueAdd::ToEnd(tracks) => playback.add_to_queue(tracks).await,
            QueueAdd::Next(tracks) => playback.add_next(tracks).await,
            QueueAdd::PickedToEnd { list, tracks } => {
                playback.add_picked_to_queue(list, tracks).await
            }
            QueueAdd::PickedNext { list, tracks } => playback.add_picked_next(list, tracks).await,
            QueueAdd::Insert { tracks, index } => playback.insert_in_queue(tracks, index).await,
        }?;
        Ok(NonZeroU32::new(added))
    }

    async fn edit_queue(&self, command: QueueEdit) -> Result<(), BridgeError> {
        let playback = self.handle.playback();
        match command {
            QueueEdit::Remove(entry) => playback.remove_entry(entry).await,
            QueueEdit::SkipTo(entry) => playback.skip_to_entry(entry).await,
            QueueEdit::Clear(BridgeQueueLane::Manual) => playback.clear_up_next().await,
            QueueEdit::Clear(BridgeQueueLane::Context) => playback.clear_playing_from().await,
        }
    }

    async fn reorder_entry(
        &self,
        entry: String,
        lane: BridgeQueueLane,
        position: u64,
    ) -> Result<bool, BridgeError> {
        self.handle.playback().reorder_entry(entry, lane, position).await
    }
}
