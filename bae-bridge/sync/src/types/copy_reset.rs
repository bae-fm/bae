//! The reset of a copy whose device id another installation uses.

use bae_bridge_shared::{BridgeCountLabel, BridgeMessage, BridgeStoredAt};

/// Core's decision to reset this copy at once: sync found that another
/// installation uses this device's id and this copy is the one behind. The
/// app closes the library, runs the device reset with no warning, and once
/// the library opens again shows `notice`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeCopyReset {
    /// Where the reset loads the library from.
    pub from: BridgeStoredAt,
    /// What to show once the library opens again. `None` when nothing was
    /// unsent, and then nothing shows.
    pub notice: Option<BridgeCopyResetNotice>,
}

/// The notice bae shows after a library finds its device id in use and
/// resets right away: a sentence that says where the library was loaded from,
/// then one sentence for each kind of unsent work the reset discarded. The app
/// joins them with a space. Mirrors `CopyResetNotice`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeCopyResetNotice {
    pub intro: BridgeMessage,
    pub counts: Vec<BridgeCountLabel>,
}

impl BridgeCopyResetNotice {
    fn from_core(notice: bae_sync_status::CopyResetNotice) -> Self {
        let bae_sync_status::CopyResetNotice { from, counts } = notice;
        Self { intro: BridgeStoredAt::from_core(from).copy_reset_notice(), counts }
    }
}

impl BridgeCopyReset {
    /// The reset of the copy `behind` another installation.
    pub fn from_core(behind: bae_sync_status::CopyBehind) -> Self {
        Self {
            from: BridgeStoredAt::from_core(behind.from.clone()),
            notice: bae_sync_status::CopyResetNotice::of(behind)
                .map(BridgeCopyResetNotice::from_core),
        }
    }
}
