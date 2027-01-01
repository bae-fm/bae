use std::error::Error;
use std::fmt;
use std::time::SystemTime;

use bae_bridge_import::{BridgePaneCommand, BridgePaneFailure};
use bae_bridge_playback::{
    bridge_playback_diagnostic_category, bridge_playback_error_reason_line,
    BridgePlaybackErrorReason,
};
use bae_bridge_shared::{
    bridge_airplay_refusal_line_key, bridge_entity_not_found_key,
    bridge_error_category_airplay_refusal, bridge_error_category_key, bridge_error_line_key,
    bridge_error_retry_can_help, bridge_error_shown_detail, bridge_play_outcome_key,
    BridgeAirPlayRefusal, BridgeAirPlayRefusalLine, BridgeEntityKind, BridgeError,
    BridgeErrorCategory, BridgeOpenError, BridgePlayOutcome,
};
use bae_bridge_sync::{bridge_sync_retry_outcome_key, BridgeSyncRetryOutcome};
use unicode_segmentation::UnicodeSegmentation;

use super::BridgeText;
use crate::{
    strings::{Argument, DesktopTimeZone, Strings},
    BridgeMessage, BridgePendingReason,
};

/// How many graphemes of a diagnostic an excerpt keeps.
const EXCERPT_GRAPHEMES: usize = 400;

/// The localized line and original diagnostic a failure shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayError {
    pub line: String,
    pub detail: Option<String>,
    pub offers_retry: bool,
}

impl DisplayError {
    pub fn new(line: String) -> Self {
        Self { line, detail: None, offers_retry: true }
    }

    /// Whether `error` has nothing to show: a silent [`BridgeError`], its own or a failed
    /// open's, or a cancelled Rust task.
    pub fn is_silent(error: &(dyn Error + 'static)) -> bool {
        if let Some(error) = error.downcast_ref::<BridgeError>() {
            return error.is_silent();
        }
        if let Some(error) = error.downcast_ref::<BridgeOpenError>() {
            return error.error().is_silent();
        }
        error
            .downcast_ref::<tokio::task::JoinError>()
            .is_some_and(tokio::task::JoinError::is_cancelled)
    }

    /// Logs at debug level that `what` ended with an error that has nothing to show.
    pub fn log_silent(what: &str, error: &(impl fmt::Debug + ?Sized)) {
        tracing::debug!(error = ?error, "{what}, with nothing to show");
    }

    pub fn from_error(error: &(dyn Error + 'static), strings: &Strings) -> Option<Self> {
        if Self::is_silent(error) {
            return None;
        }
        if let Some(error) = error.downcast_ref::<BridgeError>() {
            return error.display_error(strings);
        }
        if let Some(error) = error.downcast_ref::<BridgeOpenError>() {
            return error.display_error(strings);
        }
        Some(Self::new(error.to_string()))
    }

    /// The failures of several items as one: each failure's line on a line of its own, and
    /// their details together for "Copy details". None without a failure.
    pub fn joined(failures: &[Self]) -> Option<Self> {
        if failures.is_empty() {
            return None;
        }
        let lines: Vec<_> = failures.iter().map(|failure| failure.line.as_str()).collect();
        let details: Vec<_> =
            failures.iter().filter_map(|failure| failure.detail.as_deref()).collect();
        let detail = (!details.is_empty()).then(|| details.join("\n\n"));
        Some(Self { detail, ..Self::new(lines.join("\n")) })
    }

    pub fn detail_excerpt(&self) -> Option<String> {
        self.detail.as_deref().map(|detail| {
            match detail.grapheme_indices(true).nth(EXCERPT_GRAPHEMES) {
                Some((end, _)) => format!("{}…", &detail[..end]),
                None => detail.to_owned(),
            }
        })
    }

    pub fn adding_context(mut self, context: &str, strings: &Strings) -> Self {
        self.line = text!(strings, Localizable, "%@: %@", context, self.line).into_owned();
        self
    }

    pub fn rewording(mut self, reword: impl FnOnce(&str) -> String) -> Self {
        self.line = reword(&self.line);
        self
    }
}

pub trait LocalizedFailure {
    fn localized_line(&self, strings: &Strings) -> Option<String>;

    fn shown_detail(&self) -> Option<String> {
        None
    }

    fn offers_retry(&self) -> bool {
        true
    }

    fn display_error(&self, strings: &Strings) -> Option<DisplayError> {
        Some(DisplayError {
            line: self.localized_line(strings)?,
            detail: self.shown_detail(),
            offers_retry: self.offers_retry(),
        })
    }
}

/// Why coven holds a record's work, as a screen shows it.
pub trait PendingReasonFailure {
    /// The reason's line, with the error behind it. Held work offers no retry.
    fn display_error(&self, strings: &Strings) -> DisplayError;
}

impl PendingReasonFailure for BridgePendingReason {
    fn display_error(&self, strings: &Strings) -> DisplayError {
        let message = BridgeMessage { key: self.key.clone(), args: Vec::new() };
        DisplayError {
            line: strings.message(&message).into_owned(),
            detail: self.detail.clone(),
            offers_retry: false,
        }
    }
}

pub trait BridgeErrorDetails {
    fn unreadable_installation_library_id(&self) -> Option<&str>;

    /// Whether the failure has nothing to tell anyone: the call was cancelled, or the closing
    /// app dropped it.
    fn is_silent(&self) -> bool;

    /// Logs at error level that `what` failed with this error. A silent error is no failure,
    /// and this logs it at debug level.
    fn log_failure(&self, what: &str);

    /// What to show of this error, which [`log_failure`](Self::log_failure) logs: none for a
    /// silent error. A place that logs a failure and shows it asks here, so that it logs no
    /// error for what it shows nothing of.
    fn failure(&self, what: &str, strings: &Strings) -> Option<DisplayError>;
}

impl BridgeErrorDetails for BridgeError {
    fn unreadable_installation_library_id(&self) -> Option<&str> {
        match self {
            Self::Diagnostic {
                category: BridgeErrorCategory::UnfinishedInstallationUnreadable { library_id },
                ..
            } => Some(library_id),
            _ => None,
        }
    }

    fn is_silent(&self) -> bool {
        matches!(self, Self::Cancelled | Self::ShuttingDown)
    }

    fn log_failure(&self, what: &str) {
        if self.is_silent() {
            DisplayError::log_silent(what, self);
        } else {
            tracing::error!(error = ?self, "{what}");
        }
    }

    fn failure(&self, what: &str, strings: &Strings) -> Option<DisplayError> {
        self.log_failure(what);
        self.display_error(strings)
    }
}

impl BridgeText for BridgeErrorCategory {
    fn text(&self, strings: &Strings) -> String {
        if let Some(refusal) = bridge_error_category_airplay_refusal(self.clone()) {
            return refusal_line(&refusal, strings);
        }
        let key = bridge_error_category_key(self.clone());
        match self {
            Self::MetadataTrackCount { folder_tracks, release_tracks } => strings.core(
                &key,
                &[
                    ("folder_tracks", Argument::integer(folder_tracks)),
                    ("release_tracks", Argument::integer(release_tracks)),
                ],
            ),
            Self::TiedMediums { sides } => {
                let sides: Vec<_> = sides.iter().map(|side| side.text(strings)).collect();
                let headings = strings.and_list(sides.iter().map(String::as_str));
                strings.core(&key, &[("headings", Argument::Text(&headings))])
            }
            Self::CatalogLookupFailed { catalog, .. }
            | Self::CatalogAnswerUnreadable { catalog } => {
                strings.core(&key, &[("catalog", Argument::Text(catalog))])
            }
            _ => strings.core(&key, &[]),
        }
        .into_owned()
    }
}

fn refusal_line(refusal: &BridgeAirPlayRefusal, strings: &Strings) -> String {
    let key = bridge_airplay_refusal_line_key(&refusal.line);
    let receiver = ("receiver", Argument::Text(&refusal.receiver));
    match refusal.line {
        BridgeAirPlayRefusalLine::BackOff { seconds } => {
            let duration = strings.wait_duration(seconds);
            strings.core(&key, &[receiver, ("duration", Argument::Text(&duration))])
        }
        _ => strings.core(&key, &[receiver]),
    }
    .into_owned()
}

impl BridgeText for BridgeEntityKind {
    fn text(&self, strings: &Strings) -> String {
        strings.core(&bridge_entity_not_found_key(*self), &[]).into_owned()
    }
}

impl LocalizedFailure for BridgeError {
    fn localized_line(&self, strings: &Strings) -> Option<String> {
        match self {
            Self::Diagnostic { category, .. } => Some(category.text(strings)),
            _ => bridge_error_line_key(self).map(|key| strings.core(&key, &[]).into_owned()),
        }
    }

    fn shown_detail(&self) -> Option<String> {
        bridge_error_shown_detail(self)
    }

    fn offers_retry(&self) -> bool {
        bridge_error_retry_can_help(self)
    }
}

pub trait OpenFailure {
    fn error(&self) -> &BridgeError;
}

impl OpenFailure for BridgeOpenError {
    fn error(&self) -> &BridgeError {
        match self {
            Self::ResetOffered { error, .. }
            | Self::ResetUnfinished { error, .. }
            | Self::RestoreUnfinished { error }
            | Self::DeletionUnfinished { error }
            | Self::KeychainLocked { error }
            | Self::Failed { error } => error,
        }
    }
}

impl LocalizedFailure for BridgeOpenError {
    fn localized_line(&self, strings: &Strings) -> Option<String> {
        self.error().localized_line(strings)
    }

    fn shown_detail(&self) -> Option<String> {
        self.error().shown_detail()
    }

    fn offers_retry(&self) -> bool {
        self.error().offers_retry()
    }
}

/// The words of a diagnostic known by its category and detail. Each category has
/// a line.
pub trait DiagnosticWords {
    fn diagnostic_error(&self, detail: &str, strings: &Strings) -> DisplayError;
}

impl DiagnosticWords for BridgeErrorCategory {
    fn diagnostic_error(&self, detail: &str, strings: &Strings) -> DisplayError {
        let error = BridgeError::diagnostic(self.clone(), detail);
        DisplayError {
            line: self.text(strings),
            detail: error.shown_detail(),
            offers_retry: error.offers_retry(),
        }
    }
}

/// Why playback failed, as a screen shows it. Each failure has a line.
pub trait PlaybackFailureWords {
    fn display_error(&self, strings: &Strings) -> DisplayError;
}

impl PlaybackFailureWords for BridgePlaybackErrorReason {
    fn display_error(&self, strings: &Strings) -> DisplayError {
        match self {
            Self::Diagnostic { failure, detail } => {
                bridge_playback_diagnostic_category(*failure).diagnostic_error(detail, strings)
            }
            Self::ComputerNotReached { computer } => {
                let line = text!(strings, Core, "ui.gpui.playback.computer_not_reached", computer);
                DisplayError::new(line.into_owned())
            }
            _ => {
                let line = strings.message(&bridge_playback_error_reason_line(self));
                DisplayError::new(line.into_owned())
            }
        }
    }
}

impl LocalizedFailure for BridgePaneFailure {
    fn localized_line(&self, strings: &Strings) -> Option<String> {
        let why = self.error.localized_line(strings)?;
        Some(match self.command {
            BridgePaneCommand::Import
            | BridgePaneCommand::KeepOwnDraft
            | BridgePaneCommand::LinkSharedAlbum
            | BridgePaneCommand::Unlink
            | BridgePaneCommand::RetryCover => why,
            BridgePaneCommand::ReadFileTags => {
                text!(strings, Localizable, "Could not read file tags: %@", why).into_owned()
            }
            BridgePaneCommand::ChangeLookups => text!(
                strings,
                Localizable,
                "Could not change what identification looks up: %@",
                why
            )
            .into_owned(),
            BridgePaneCommand::ChangeSearchWords => text!(
                strings,
                Localizable,
                "Could not change what identification searches by: %@",
                why
            )
            .into_owned(),
            BridgePaneCommand::ChangeAgreements => {
                text!(strings, Localizable, "Could not change what counts as an agreement: %@", why)
                    .into_owned()
            }
        })
    }

    fn shown_detail(&self) -> Option<String> {
        self.error.shown_detail()
    }

    fn offers_retry(&self) -> bool {
        self.error.offers_retry()
    }
}

pub trait PlayOutcomeLine {
    fn shown(&self, strings: &Strings) -> Option<DisplayError>;
}

impl PlayOutcomeLine for BridgePlayOutcome {
    fn shown(&self, strings: &Strings) -> Option<DisplayError> {
        let key = bridge_play_outcome_key(self)?;
        let line = match self {
            Self::PlayingWithoutTracks { count } | Self::PlayingWithoutReleases { count } => {
                strings.core(&key, &[("count", Argument::integer(count))])
            }
            _ => strings.core(&key, &[]),
        };
        Some(DisplayError::new(line.into_owned()))
    }
}

pub trait SyncRetryFailure {
    fn failure(&self, strings: &Strings, zone: Option<&DesktopTimeZone>) -> Option<DisplayError>;
}

impl SyncRetryFailure for BridgeSyncRetryOutcome {
    fn failure(&self, strings: &Strings, zone: Option<&DesktopTimeZone>) -> Option<DisplayError> {
        if let Self::Failed { error } = self {
            return error.display_error(strings);
        }
        let key = bridge_sync_retry_outcome_key(self)?;
        let line = match self {
            Self::CoolingDown { until } => retry_line(*until, &key, strings, zone),
            _ => strings.core(&key, &[]).into_owned(),
        };
        Some(DisplayError::new(line))
    }
}

fn retry_line(
    until: SystemTime,
    key: &str,
    strings: &Strings,
    zone: Option<&DesktopTimeZone>,
) -> String {
    match zone.and_then(|zone| strings.retry_time(until, zone)) {
        Some(time) => strings.core(key, &[("until", Argument::Text(&time))]),
        None => text!(strings, Core, "core.error.category.internal"),
    }
    .into_owned()
}
