//! Where a library is stored, and the words of a reset that loads the library
//! on this device again from there.

use super::{BridgeMessage, BridgeMessageArg};
use bae_sync_status::StoredAt;

/// Where a library is stored, as the words about it name the place. Mirrors
/// `StoredAt`, whose cloud also says which provider it is.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeStoredAt {
    Cloud,
    /// On another computer, by its name.
    Computer {
        name: String,
    },
    /// On this computer, which keeps the library: the shared copy.
    ThisComputer,
}

impl BridgeStoredAt {
    pub fn from_core(stored_at: StoredAt) -> Self {
        match stored_at {
            StoredAt::Cloud(_) => Self::Cloud,
            StoredAt::Computer(name) => Self::Computer { name },
            StoredAt::ThisComputer => Self::ThisComputer,
        }
    }

    /// The message of the sentence for this place.
    fn message(&self, keys: PlacedKeys) -> BridgeMessage {
        match self {
            Self::Cloud => BridgeMessage::plain(keys.cloud),
            Self::Computer { name } => BridgeMessage {
                key: keys.computer.to_string(),
                args: vec![BridgeMessageArg::new("computer", name.clone())],
            },
            Self::ThisComputer => BridgeMessage::plain(keys.shared_copy),
        }
    }

    /// The button that offers a reset ("Reset from cloud…").
    pub fn reset_offer(&self) -> BridgeMessage {
        self.message(PlacedKeys {
            cloud: "core.sync.reset_from_cloud",
            computer: "core.sync.reset_from_computer",
            shared_copy: "core.sync.reset_from_shared_copy",
        })
    }

    /// The line that says a reset stopped partway.
    pub fn reset_unfinished(&self) -> BridgeMessage {
        self.message(PlacedKeys {
            cloud: "core.sync.reset_unfinished_from_cloud",
            computer: "core.sync.reset_unfinished_from_computer",
            shared_copy: "core.sync.reset_unfinished_from_shared_copy",
        })
    }

    /// The first sentence of the notice after bae reset this copy by itself.
    pub fn copy_reset_notice(&self) -> BridgeMessage {
        self.message(PlacedKeys {
            cloud: "core.sync.copy_reset.notice",
            computer: "core.sync.copy_reset.notice_from_computer",
            shared_copy: "core.sync.copy_reset.notice_from_shared_copy",
        })
    }

    /// What a restore over this device's copy does, before the person's code
    /// starts it.
    pub fn restore_warning(&self) -> BridgeMessage {
        self.message(PlacedKeys {
            cloud: "core.sync.restore_device.warning",
            computer: "core.sync.restore_device.warning_from_computer",
            shared_copy: "core.sync.restore_device.warning_from_shared_copy",
        })
    }

    /// The line that says the library's data there is damaged.
    pub fn data_damaged(&self) -> BridgeMessage {
        self.message(PlacedKeys {
            cloud: "core.sync.cause.data_damaged",
            computer: "core.sync.cause.data_damaged_on_computer",
            shared_copy: "core.sync.cause.data_damaged_in_shared_copy",
        })
    }
}

/// The `Core` table keys of one sentence, for each place a library is stored.
struct PlacedKeys {
    cloud: &'static str,
    /// Takes the computer's name as `computer`.
    computer: &'static str,
    shared_copy: &'static str,
}

/// The words of a reset, each of which names where the library is loaded from
/// again: the cloud, a computer by its name, or the shared copy on this
/// computer.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeResetWords {
    /// The button that offers the reset ("Reset from cloud…").
    pub offer: BridgeMessage,
    /// The question before it ("Reset from cloud?").
    pub question: BridgeMessage,
    /// While it runs ("Resetting from cloud…").
    pub running: BridgeMessage,
    /// The title once it failed ("Could not reset from cloud").
    pub failed: BridgeMessage,
    /// The line of a library whose reset stopped partway ("Reset from cloud did
    /// not finish.").
    pub unfinished: BridgeMessage,
    /// The action that finishes it ("Finish reset from cloud").
    pub finish: BridgeMessage,
    /// The question before finishing it ("Finish reset from cloud?").
    pub finish_question: BridgeMessage,
    /// Why damaged data needs the reset ("Some of the library's data in the
    /// cloud is damaged and cannot be used.").
    pub data_damaged: BridgeMessage,
}

/// The words of a reset that loads the library from `from`.
#[uniffi::export]
pub fn bridge_reset_words(from: BridgeStoredAt) -> BridgeResetWords {
    BridgeResetWords {
        offer: from.reset_offer(),
        question: from.message(PlacedKeys {
            cloud: "core.sync.reset_question_from_cloud",
            computer: "core.sync.reset_question_from_computer",
            shared_copy: "core.sync.reset_question_from_shared_copy",
        }),
        running: from.message(PlacedKeys {
            cloud: "core.sync.resetting_from_cloud",
            computer: "core.sync.resetting_from_computer",
            shared_copy: "core.sync.resetting_from_shared_copy",
        }),
        failed: from.message(PlacedKeys {
            cloud: "core.sync.reset_failed_from_cloud",
            computer: "core.sync.reset_failed_from_computer",
            shared_copy: "core.sync.reset_failed_from_shared_copy",
        }),
        unfinished: from.reset_unfinished(),
        finish: from.message(PlacedKeys {
            cloud: "core.sync.finish_reset_from_cloud",
            computer: "core.sync.finish_reset_from_computer",
            shared_copy: "core.sync.finish_reset_from_shared_copy",
        }),
        finish_question: from.message(PlacedKeys {
            cloud: "core.sync.finish_reset_question_from_cloud",
            computer: "core.sync.finish_reset_question_from_computer",
            shared_copy: "core.sync.finish_reset_question_from_shared_copy",
        }),
        data_damaged: from.data_damaged(),
    }
}
