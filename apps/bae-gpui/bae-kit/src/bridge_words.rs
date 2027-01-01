//! Localized presentation of bridge values.

mod catalog_labels;
mod credits;
mod errors;
mod files;
mod import;
mod invite;
mod lookup;
mod measurements;
mod metadata;
mod musicbrainz;
mod playback;
mod sheets;
mod statements;
mod status;
mod subsonic;
mod transfers;
mod watched_folder;

pub use catalog_labels::{
    comma_line, person_picture_from_computer, CatalogSaysLine, DisplayName, SourceNamed,
    SourceNames, StarsNumber, Title,
};
pub use credits::{CreditLineText, NameRun, NameSentence};
pub use errors::{
    BridgeErrorDetails, DiagnosticWords, DisplayError, LocalizedFailure, OpenFailure,
    PendingReasonFailure, PlayOutcomeLine, PlaybackFailureWords, SyncRetryFailure,
};
pub use files::DamageWords;
pub use import::{bridge_import_step_line, FolderCheckWords, InvalidReasonNotice, NeedsYouWords};
pub use invite::InviteWords;
pub use lookup::{CatalogFailureWords, LookupFailureWords};
pub use measurements::{
    percent_points, transfer_throughput, ShownBytesProgress, ShownFileSize, ShownText,
};
pub use metadata::{sample_rate_text, FactList, HeadingText, PressingText, SpokenAudioText};
pub use musicbrainz::bridge_musicbrainz_busy_line;
pub use playback::{
    side_pause_countdown_enabled, AirPlayCodeWords, CountdownWords, ProductName, SidePauseWords,
    SIDE_PAUSE_CHOICES,
};
pub use sheets::SheetRefusalWords;
pub use statements::{Stated, StatedValue};
pub use status::{
    cloud_provider_name, AdminChangeWords, InviteProgress, Label, LastSyncedWords,
    LibraryStateWords, MemberAccessWords, MemberRoleWords, SharingWords, StatusTone, StatusWords,
    StorageAccountWords, SyncWords,
};
pub use subsonic::SubsonicNotRunningWords;
pub use transfers::{
    queued_files_text, DownloadKindWords, DownloadWords, MetadataActivityText, MoveFileBytes,
    OutputWords, StorageActionWords, StorageWords, TransferBytes, UploadQueueWaitText,
};
pub use watched_folder::{network_folder_line, UnwatchedReasonWords};

use crate::strings::Strings;

/// Text that describes a bridge value in the active locale.
pub trait BridgeText {
    fn text(&self, strings: &Strings) -> String;
}

#[cfg(test)]
mod album_rating_text_tests;
#[cfg(test)]
mod catalog_plural_forms_tests;
#[cfg(test)]
mod countdown_words_tests;
#[cfg(test)]
mod credit_line_text_tests;
#[cfg(test)]
mod credit_role_text_tests;
#[cfg(test)]
mod desktop_dates_tests;
#[cfg(test)]
mod display_error_tests;
#[cfg(test)]
mod fact_list_tests;
#[cfg(test)]
mod file_size_text_tests;
#[cfg(test)]
mod invite_words_tests;
#[cfg(test)]
mod locale_number_format_tests;
#[cfg(test)]
mod lookup_words_tests;
#[cfg(test)]
mod move_to_this_mac_words_tests;
#[cfg(test)]
mod pane_failure_tests;
#[cfg(test)]
mod play_outcome_line_tests;
#[cfg(test)]
mod pressing_text_tests;
#[cfg(test)]
mod sync_words_tests;

#[cfg(test)]
pub(crate) fn strings(language: &str) -> Strings {
    use crate::strings::{LocalePreferences, MessageBugs};

    let locales = LocalePreferences { languages: vec![language.into()], ..Default::default() };
    Strings::new(locales.resolve(), MessageBugs::new(|detail| panic!("{detail}")))
}
