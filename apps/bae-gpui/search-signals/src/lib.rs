//! Badges for the signals that identify a release.

use bae_gpui_bae_kit::strings::Strings;
use bae_gpui_bae_kit::{text, BridgeLookupStep};

/// The identifying signals, as a failure line or a run's lookup row name them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    DiscId,
    Barcode,
    Catalog,
    Isrc,
}

impl Signal {
    /// The signal's name on its own, as a row's label.
    pub fn label(self, strings: &Strings) -> String {
        match self {
            Self::DiscId => text!(strings, Localizable, "Disc ID"),
            Self::Barcode => text!(strings, Localizable, "Barcode"),
            Self::Catalog => text!(strings, Localizable, "Catalog"),
            Self::Isrc => text!(strings, Localizable, "ISRC"),
        }
        .into_owned()
    }
}

/// How a screen words a signal, or a step that asked a catalog.
pub trait SignalBadgeStyle {
    /// The name inside a sentence: a proper noun keeps its capitals and the
    /// rest are common nouns.
    fn sentence_label(&self, strings: &Strings) -> String;
}

impl SignalBadgeStyle for Signal {
    fn sentence_label(&self, strings: &Strings) -> String {
        match self {
            Self::DiscId => text!(strings, Localizable, "Disc ID"),
            Self::Barcode => text!(strings, Localizable, "barcode"),
            Self::Catalog => text!(strings, Localizable, "catalog number"),
            Self::Isrc => text!(strings, Localizable, "ISRC"),
        }
        .into_owned()
    }
}

/// A step asks by an identifier, or by the title the run searched.
impl SignalBadgeStyle for BridgeLookupStep {
    fn sentence_label(&self, strings: &Strings) -> String {
        match self {
            Self::DiscId => Signal::DiscId.sentence_label(strings),
            Self::Barcode => Signal::Barcode.sentence_label(strings),
            Self::Catalog => Signal::Catalog.sentence_label(strings),
            Self::Isrc => Signal::Isrc.sentence_label(strings),
            Self::TitleSearch => text!(strings, Localizable, "title search").into_owned(),
            Self::Pressing => text!(strings, Localizable, "pressing lookup").into_owned(),
        }
    }
}

#[cfg(test)]
mod signal_badge_style_tests;
