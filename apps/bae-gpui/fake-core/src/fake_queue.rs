use std::num::NonZeroU32;

use bae_gpui_bae_kit::{BridgeError, BridgeQueueLane};
use bae_gpui_bae_kit_services::{QueueAdd, QueueCommands, QueueEdit};

use crate::OwedAnswers;

pub struct FakeQueue {
    pub line: OwedAnswers,
    pub add: Result<Option<NonZeroU32>, BridgeError>,
    pub edit: Result<(), BridgeError>,
    pub move_entry: Result<bool, BridgeError>,
}

impl QueueCommands for FakeQueue {
    async fn add_to_queue(&self, add: QueueAdd) -> Result<Option<NonZeroU32>, BridgeError> {
        self.line.call("add_to_queue", &format!("{add:?}"), || self.add.clone()).await
    }

    async fn edit_queue(&self, command: QueueEdit) -> Result<(), BridgeError> {
        self.line.call("edit_queue", &format!("{command:?}"), || self.edit.clone()).await
    }

    async fn reorder_entry(
        &self,
        entry: String,
        lane: BridgeQueueLane,
        position: u64,
    ) -> Result<bool, BridgeError> {
        self.line
            .call("reorder_entry", &format!("{entry}, {lane:?}, {position}"), || {
                self.move_entry.clone()
            })
            .await
    }
}
