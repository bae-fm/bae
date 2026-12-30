//! What a candidate's files say that identification looks up and narrows by,
//! as one [`Signals`] value per extraction pass. Embedded tags are not a
//! signal; they seed the file-metadata import instead. Import's extraction
//! reads them off the files.

pub mod artwork;
pub mod audio;
pub mod barcode;
pub mod disc_id;
pub mod origin;
pub mod text;

pub use artwork::{ArtworkImageNumber, ArtworkScan};
pub use audio::AudioFacts;
pub use barcode::BarcodeSignal;
pub use disc_id::{ComputedDiscId, DiscIdSignal};
pub use origin::{SourcedValue, TextOrigin};
pub use text::{TextLine, TextSignal};

use bae_catalogs::{AudioOrigin, InternalFailure};

/// The signals extracted from one candidate's files, streamed as snapshots
/// while the artwork is read: what a pane shows of them, and the text lines
/// that results are ranked against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signals {
    pub pane: PaneSignals,
    /// Every line of the candidate's own text, in reading order, which
    /// results are ranked against.
    pub text_pool: Vec<TextLine>,
}

/// The signals as a pane shows them: [`Signals`] without the pooled text
/// lines, which only a ranking of results reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaneSignals {
    /// What the files say about where the audio came from; it decides
    /// whether a sheet is hashed and sets aside rows it contradicts.
    pub origin: AudioOrigin,
    pub disc_id: DiscIdSignal,
    pub barcode: BarcodeSignal,
    pub text: TextSignal,
    /// Each audio file's ISRC, as [`bae_catalogs::isrc::code`] reads its tag, in the
    /// files' order; a file whose tags carry none adds nothing. They are
    /// looked up on MusicBrainz, and say where the recordings were registered
    /// (see [`bae_catalogs::isrc::registered_in`]).
    pub isrcs: Vec<String>,
    /// Each track's title, in the tracks' order: its file's title tag, or
    /// failing that its file name without the track number. Empty unless
    /// every track is a file of its own, each has one, and the files' own
    /// numbers put them in that order.
    pub track_titles: Vec<String>,
}

/// [`Signals`] once the extraction stopped scanning: the barcode and the text
/// signals are each settled, failed or absent. A write of a verdict stores
/// these.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettledSignals(Signals);

impl SettledSignals {
    /// `signals` as settled ones; `None` while the barcode or the text signal
    /// is still scanning.
    pub fn of(signals: Signals) -> Option<Self> {
        let scanning = matches!(signals.barcode, BarcodeSignal::Scanning { .. })
            || matches!(signals.text, TextSignal::Scanning { .. });
        (!scanning).then_some(Self(signals))
    }

    /// The signals, to build on as ones that a later pass may scan again.
    pub fn into_signals(self) -> Signals {
        self.0
    }
}

impl std::ops::Deref for SettledSignals {
    type Target = Signals;

    fn deref(&self) -> &Signals {
        &self.0
    }
}

impl std::ops::Deref for Signals {
    type Target = PaneSignals;

    fn deref(&self) -> &PaneSignals {
        &self.pane
    }
}

impl std::ops::DerefMut for Signals {
    fn deref_mut(&mut self) -> &mut PaneSignals {
        &mut self.pane
    }
}

impl Signals {
    /// How bae broke reading the folder's files, when it did: the disc ID's
    /// derivation first, then the artwork's reading, which fails the barcode
    /// and text signals together.
    pub fn failure(&self) -> Option<&InternalFailure> {
        match (&self.disc_id, &self.barcode, &self.text) {
            (DiscIdSignal::Failed { failure }, _, _)
            | (_, BarcodeSignal::Failed { failure, .. }, _)
            | (_, _, TextSignal::Failed { failure, .. }) => Some(failure),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "signals_tests.rs"]
mod tests;
