use std::error::Error;
use std::time::SystemTime;

use bae_bridge_import::{BridgePaneCommand, BridgePaneFailure};
use bae_bridge_playback::{bridge_playback_error_reason_line, BridgePlaybackErrorReason};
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

/// The localized line and original diagnostic a failure shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayError {
    pub line: String,
    pub detail: Option<String>,
    pub offers_retry: bool,
    pub is_bug: bool,
}

impl DisplayError {
    pub fn new(line: String) -> Self {
        Self { line, detail: None, offers_retry: true, is_bug: false }
    }

    pub fn from_error(error: &(dyn Error + 'static), strings: &Strings) -> Option<Self> {
        if let Some(error) = error.downcast_ref::<BridgeError>() {
            return error.display_error(strings);
        }
        if let Some(error) = error.downcast_ref::<BridgeOpenError>() {
            return error.display_error(strings);
        }
        if error
            .downcast_ref::<tokio::task::JoinError>()
            .is_some_and(tokio::task::JoinError::is_cancelled)
        {
            return None;
        }
        Some(Self::new(error.to_string()))
    }

    pub fn detail_excerpt(&self) -> Option<String> {
        self.detail.as_deref().map(|detail| excerpt(detail, 400))
    }

    pub fn detail_summary(&self) -> Option<String> {
        let first = self
            .detail
            .as_deref()?
            .split(['\n', '\r', '\u{000b}', '\u{000c}', '\u{0085}', '\u{2028}', '\u{2029}'])
            .next()?
            .trim();
        (!first.is_empty()).then(|| excerpt(first, 180))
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

fn excerpt(text: &str, length: usize) -> String {
    match text.grapheme_indices(true).nth(length) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_owned(),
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

    fn is_bug(&self) -> bool {
        false
    }

    fn display_error(&self, strings: &Strings) -> Option<DisplayError> {
        Some(DisplayError {
            line: self.localized_line(strings)?,
            detail: self.shown_detail(),
            offers_retry: self.offers_retry(),
            is_bug: self.is_bug(),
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
            is_bug: false,
        }
    }
}

pub trait BridgeErrorDetails {
    fn unreadable_installation_library_id(&self) -> Option<&str>;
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
                let headings = strings.list().format_to_string(sides.iter().map(String::as_str));
                strings.core(&key, &[("headings", Argument::Text(&headings))])
            }
            Self::PersonLookupFailed { person } => {
                strings.core(&key, &[("person", Argument::Text(person))])
            }
            Self::CatalogLookupFailed { catalog, .. } => {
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

    fn is_bug(&self) -> bool {
        matches!(self, Self::Diagnostic { category: BridgeErrorCategory::Internal, .. })
    }
}

pub trait OpenFailure {
    fn error(&self) -> &BridgeError;
}

impl OpenFailure for BridgeOpenError {
    fn error(&self) -> &BridgeError {
        match self {
            Self::ResetFromCloud { error }
            | Self::ReplacementUnfinished { error, .. }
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

    fn is_bug(&self) -> bool {
        self.error().is_bug()
    }
}

impl LocalizedFailure for BridgePlaybackErrorReason {
    fn localized_line(&self, strings: &Strings) -> Option<String> {
        match self {
            Self::Diagnostic { error } => error.localized_line(strings),
            _ => bridge_playback_error_reason_line(self)
                .map(|message| strings.message(&message).into_owned()),
        }
    }

    fn shown_detail(&self) -> Option<String> {
        match self {
            Self::Diagnostic { error } => error.shown_detail(),
            _ => None,
        }
    }

    fn offers_retry(&self) -> bool {
        match self {
            Self::Diagnostic { error } => error.offers_retry(),
            _ => true,
        }
    }

    fn is_bug(&self) -> bool {
        matches!(self, Self::Diagnostic { error } if error.is_bug())
    }
}

pub trait PaneFailureLine {
    fn line(&self, strings: &Strings) -> Option<String>;
}

impl PaneFailureLine for BridgePaneFailure {
    fn line(&self, strings: &Strings) -> Option<String> {
        let why = self.error.localized_line(strings)?;
        Some(match self.command {
            BridgePaneCommand::Import
            | BridgePaneCommand::KeepOwnDraft
            | BridgePaneCommand::LinkSharedAlbum
            | BridgePaneCommand::Unlink => why,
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
    fn failure(&self, strings: &Strings, zone: &DesktopTimeZone) -> Option<DisplayError>;
}

impl SyncRetryFailure for BridgeSyncRetryOutcome {
    fn failure(&self, strings: &Strings, zone: &DesktopTimeZone) -> Option<DisplayError> {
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

fn retry_line(until: SystemTime, key: &str, strings: &Strings, zone: &DesktopTimeZone) -> String {
    match strings.retry_time(until, zone) {
        Some(time) => strings.core(key, &[("until", Argument::Text(&time))]),
        None => text!(strings, Core, "core.error.category.internal"),
    }
    .into_owned()
}
