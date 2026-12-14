//! The reset of a copy whose device id another installation uses.

use bae_bridge_shared::BridgeCountLabel;

/// Core's decision to reset this copy at once: sync found that another
/// installation uses this device's id and this copy is the one behind. The
/// app closes the library, runs the device reset with no warning, and once
/// the library opens again shows `notice`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeCopyReset {
    /// What to show once the library opens again. `None` when nothing was
    /// unsent, and then nothing shows.
    pub notice: Option<BridgeCopyResetNotice>,
}

/// The notice bae shows after a library finds its device id in use and
/// resets right away: its first sentence, then one sentence for each kind of
/// unsent work the reset discarded. The app looks up the words of each
/// sentence by its `Core` table key and joins them with a space. Mirrors
/// `CopyResetNotice`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeCopyResetNotice {
    pub intro_key: String,
    pub counts: Vec<BridgeCountLabel>,
}

mirror_struct! {
    BridgeCopyResetNotice = bae_sync_status::CopyResetNotice,
    from_core: fn,
    fields: { intro_key, counts },
}

impl BridgeCopyReset {
    /// The reset of a copy that did not send `unsent`.
    pub fn from_core(unsent: coven::UnsentWork) -> Self {
        Self {
            notice: bae_sync_status::CopyResetNotice::of(unsent)
                .map(BridgeCopyResetNotice::from_core),
        }
    }
}
