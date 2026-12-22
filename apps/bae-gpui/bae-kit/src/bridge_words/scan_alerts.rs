use bae_bridge_import::{BridgeFolderScanAlert, BridgeFolderScanProblem, BridgeUnwatchedCause};

use super::DisplayError;
use crate::strings::Strings;

/// The alert for a watched folder that could not be read, or is not watched for changes.
pub trait ScanAlertWords {
    fn alert(&self, strings: &Strings) -> DisplayError;
}

impl ScanAlertWords for BridgeFolderScanAlert {
    fn alert(&self, strings: &Strings) -> DisplayError {
        let name = self.folder.name.as_str();
        let (line, detail) = match &self.problem {
            BridgeFolderScanProblem::Failed { error } => {
                (text!(strings, Core, "ui.import.folder.scan_failed", name), error.clone())
            }
            BridgeFolderScanProblem::NotWatched { reason } => {
                let directory = reason.shown_directory.as_str();
                let detail = match reason.cause {
                    BridgeUnwatchedCause::LimitReached => text!(
                        strings,
                        Core,
                        "ui.import.folder.not_watched.limit_reached",
                        directory,
                        name
                    ),
                    BridgeUnwatchedCause::Refused => text!(
                        strings,
                        Core,
                        "ui.import.folder.not_watched.refused",
                        directory,
                        name,
                        reason.message.as_str()
                    ),
                };
                (text!(strings, Core, "ui.import.folder.not_watched", name), detail.into_owned())
            }
        };
        DisplayError {
            line: line.into_owned(),
            detail: Some(detail),
            offers_retry: false,
            is_bug: false,
        }
    }
}
