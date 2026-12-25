use bae_bridge_import::{
    bridge_network_folder_check_minutes, bridge_network_folder_watch_key, BridgeUnwatchedCause,
    BridgeUnwatchedReason,
};

use crate::strings::{Argument, Strings};

/// Why bae could not watch a directory in a watched folder, as the person reads it.
pub trait UnwatchedReasonWords {
    fn words(&self, folder_name: &str, strings: &Strings) -> String;
}

impl UnwatchedReasonWords for BridgeUnwatchedReason {
    fn words(&self, folder_name: &str, strings: &Strings) -> String {
        let directory = self.shown_directory.as_str();
        match self.cause {
            BridgeUnwatchedCause::LimitReached => text!(
                strings,
                Core,
                "ui.import.folder.not_watched.limit_reached",
                directory,
                folder_name
            ),
            BridgeUnwatchedCause::Refused => text!(
                strings,
                Core,
                "ui.import.folder.not_watched.refused",
                directory,
                folder_name,
                self.message.as_str()
            ),
        }
        .into_owned()
    }
}

/// How bae checks a watched folder on a network volume.
pub fn network_folder_line(strings: &Strings) -> String {
    let minutes = bridge_network_folder_check_minutes();
    strings
        .core(&bridge_network_folder_watch_key(), &[("minutes", Argument::integer(&minutes))])
        .into_owned()
}
