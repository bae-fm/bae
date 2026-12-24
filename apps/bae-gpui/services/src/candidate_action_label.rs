//! What each of core's candidate actions is called.

use bae_gpui_bae_kit::{strings::Strings, text, BridgeCandidateAction};

pub trait CandidateActionLabel {
    /// What the action is called. The name carries no count: a surface that states how many
    /// folders the action applies to draws that number of its own, beside the name.
    fn label(self, strings: &Strings) -> String;

    /// The name with the number of folders it applies to, for a surface with nowhere to put the
    /// number separately, such as a menu item.
    fn label_with_count(self, count: u64, strings: &Strings) -> String;

    /// What the action is called in one row's menu, where it names that row's candidate rather
    /// than a selection.
    fn row_label(self, strings: &Strings) -> String;
}

impl CandidateActionLabel for BridgeCandidateAction {
    fn label(self, strings: &Strings) -> String {
        match self {
            Self::Import => text!(strings, Localizable, "Import"),
            Self::Identify => text!(strings, Localizable, "Identify selected"),
            Self::CancelIdentification => {
                text!(strings, Localizable, "Stop identifying selected")
            }
            Self::CancelImport => text!(strings, Localizable, "Cancel import of selected"),
            Self::RetryIdentification => {
                text!(strings, Localizable, "Retry failed identification")
            }
            Self::ResetToFileMetadata => text!(strings, Localizable, "Reset to file metadata"),
            Self::ClearMetadata => text!(strings, Localizable, "Clear metadata"),
            Self::Combine => text!(strings, Localizable, "Combine as one release"),
            Self::Separate => text!(strings, Localizable, "Keep as separate releases"),
            Self::Skip => text!(strings, Localizable, "Skip selected"),
            Self::Restore => text!(strings, Localizable, "Restore to pending"),
            Self::RevealFolder => text!(strings, Core, "ui.gpui.file_manager.show_folder"),
        }
        .into_owned()
    }

    fn label_with_count(self, count: u64, strings: &Strings) -> String {
        let label = self.label(strings);
        let count = i64::try_from(count).expect("a list's rows fit in i64");
        text!(strings, Localizable, "%@ (%lld)", label, count).into_owned()
    }

    fn row_label(self, strings: &Strings) -> String {
        match self {
            Self::Identify => text!(strings, Localizable, "Identify").into_owned(),
            Self::CancelIdentification => {
                text!(strings, Localizable, "Stop identifying").into_owned()
            }
            Self::CancelImport => text!(strings, Localizable, "Cancel import").into_owned(),
            Self::Skip => text!(strings, Localizable, "Skip").into_owned(),
            Self::Restore => text!(strings, Localizable, "Unskip").into_owned(),
            Self::Import
            | Self::RetryIdentification
            | Self::ResetToFileMetadata
            | Self::ClearMetadata
            | Self::Combine
            | Self::Separate
            | Self::RevealFolder => self.label(strings),
        }
    }
}
