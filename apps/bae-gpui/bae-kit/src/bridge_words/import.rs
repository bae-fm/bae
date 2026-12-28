//! What the import screens say about a folder.

use std::borrow::Cow;

use bae_bridge_import::{
    bridge_folder_check_key, bridge_import_phase_key, bridge_invalid_reason_advice_key,
    bridge_invalid_reason_key, bridge_prepare_step_key, BridgeBadgeTone, BridgeFolderCheck,
    BridgeImportStep, BridgeInvalidReason, BridgeMediumConflict, BridgeNeedsYouReason,
    BridgePendingBadge, BridgePrepareStep,
};
use bae_bridge_shared::BridgeMessage;

use super::{metadata::kilohertz_number, BridgeText, StatusTone};
use crate::strings::{Argument, Strings};

/// Why a Found row waits on the person.
pub trait NeedsYouWords {
    /// The few words the row's badge says.
    fn badge_label(&self, strings: &Strings) -> Cow<'static, str>;
    /// The sentence the Find online page opens with, saying what happened.
    fn sentence(&self, strings: &Strings) -> Cow<'static, str>;
    /// Whether the lookup offered releases to pick from, which decides how keeping the folder's
    /// own draft is worded: none of these, or keep mine.
    fn offered_releases(&self) -> bool;
}

impl NeedsYouWords for BridgeNeedsYouReason {
    fn badge_label(&self, strings: &Strings) -> Cow<'static, str> {
        match self {
            Self::Matches { count } => text!(strings, Localizable, "%lld matches", *count),
            Self::NoTracklist => text!(strings, Localizable, "No tracklist"),
            Self::NotFound => text!(strings, Localizable, "Not found"),
            Self::NothingToLookUp => text!(strings, Localizable, "Nothing to look up"),
        }
    }

    fn sentence(&self, strings: &Strings) -> Cow<'static, str> {
        match self {
            Self::Matches { count } => {
                text!(strings, Localizable, "We found %lld releases that could be this.", *count)
            }
            Self::NoTracklist => text!(
                strings,
                Localizable,
                "The catalog does not list this release’s tracks, so we could not check it fits."
            ),
            Self::NotFound => text!(strings, Localizable, "No catalog has this."),
            Self::NothingToLookUp => text!(
                strings,
                Localizable,
                "Your folder has no Disc ID, barcode, catalog number or names to search with."
            ),
        }
    }

    fn offered_releases(&self) -> bool {
        match self {
            Self::Matches { .. } | Self::NoTracklist => true,
            Self::NotFound | Self::NothingToLookUp => false,
        }
    }
}

/// What a failed check of the found release against the folder says.
pub trait FolderCheckWords {
    /// The check's sentence. None for audio no CD holds whose rate is not at hand, since the
    /// sentence states the rate.
    fn line(&self, strings: &Strings) -> Option<String>;
}

impl FolderCheckWords for BridgeFolderCheck {
    fn line(&self, strings: &Strings) -> Option<String> {
        let key = bridge_folder_check_key(self);
        match self {
            Self::MediumDisagrees {
                folder: BridgeMediumConflict::NotCdAudio { sample_rate_hz },
            } => {
                let rate = kilohertz_number(i64::from((*sample_rate_hz)?), strings);
                Some(strings.core(&key, &[("rate", Argument::Text(&rate))]).into_owned())
            }
            Self::SourceTracksUnknown
            | Self::MediumDisagrees { folder: BridgeMediumConflict::CdRip } => {
                Some(strings.core(&key, &[]).into_owned())
            }
        }
    }
}

/// The few words a row's badge says about why the row waits on the person.
impl BridgeText for BridgePendingBadge {
    fn text(&self, strings: &Strings) -> String {
        match self {
            Self::NeedsYou { reason } => reason.badge_label(strings),
            Self::LookupError => text!(strings, Localizable, "Lookup error"),
            Self::Error => text!(strings, Localizable, "Error"),
            Self::ImportError => text!(strings, Localizable, "Import error"),
        }
        .into_owned()
    }
}

impl From<BridgeBadgeTone> for StatusTone {
    fn from(tone: BridgeBadgeTone) -> Self {
        match tone {
            BridgeBadgeTone::Attention => Self::Warning,
            BridgeBadgeTone::Failure => Self::Danger,
        }
    }
}

/// The line that names the step a running import is at.
pub fn bridge_import_step_line(step: &BridgeImportStep) -> BridgeMessage {
    let key = match step {
        BridgeImportStep::Preparing { step } => bridge_prepare_step_key(*step),
        BridgeImportStep::Running { phase } => bridge_import_phase_key(*phase),
    };
    BridgeMessage { key, args: Vec::new() }
}

/// What a place where a person waits for MusicBrainz says while it turns everyone away: the
/// words an import's line has.
pub fn bridge_musicbrainz_busy_line() -> BridgeMessage {
    bridge_import_step_line(&BridgeImportStep::Preparing {
        step: BridgePrepareStep::MusicBrainzBusy,
    })
}

/// The line that says why bae can't import a folder.
impl BridgeText for BridgeInvalidReason {
    fn text(&self, strings: &Strings) -> String {
        let key = bridge_invalid_reason_key(self.clone());
        match self {
            Self::SameName { name } => strings.core(&key, &[("name", Argument::Text(name))]),
            Self::DamagedAudio { count } => {
                strings.core(&key, &[("count", Argument::unsigned(count))])
            }
            Self::DeepAudio { name, bits } => strings
                .core(&key, &[("name", Argument::Text(name)), ("bits", Argument::unsigned(bits))]),
            Self::NoValidAudio => strings.core(&key, &[]),
        }
        .into_owned()
    }
}

/// What a skipped folder's notice says under its title.
pub trait InvalidReasonNotice {
    /// Why bae can't import the folder, followed by how to repair it.
    fn notice(&self, strings: &Strings) -> String;
}

impl InvalidReasonNotice for BridgeInvalidReason {
    fn notice(&self, strings: &Strings) -> String {
        let reason = self.text(strings);
        let advice = strings.core(&bridge_invalid_reason_advice_key(self.clone()), &[]);
        text!(strings, Core, "core.import.invalid.notice", reason, advice).into_owned()
    }
}
