//! The platform's artwork analyzer: one sync decode per image yields its
//! barcodes and text. Each app that imports registers one once the library is
//! open, and the checks of stored answers, and the runs that have to read
//! pictures before they answer, wait until it does.

use bae_diagnostics::kind_only_error;
use bae_types::barcode::Barcode;
use unicode_segmentation::UnicodeSegmentation;

/// What one pass over an image surfaces, from a single decode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtworkAnalysis {
    /// The payloads of the barcodes the detector found.
    pub barcodes: Vec<String>,
    /// One per visual line, in the recognizer's order. An analyzer returns
    /// each line as it read it.
    pub text_lines: Vec<String>,
}

impl ArtworkAnalysis {
    /// An image nothing was read off.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn empty() -> Self {
        Self { barcodes: Vec::new(), text_lines: Vec::new() }
    }

    /// The analysis bae reads clues from: each line without the spaces at its
    /// ends, keeping those that then have 3 to 80 characters, as a reader
    /// counts them.
    pub(crate) fn with_readable_lines(mut self) -> Self {
        self.text_lines = self
            .text_lines
            .iter()
            .map(|line| line.trim())
            .filter(|line| (3..=80).contains(&line.graphemes(true).count()))
            .map(str::to_string)
            .collect();
        self
    }

    /// The codes on the image: detector payloads first, then lines that are
    /// the digits printed under bars — which catch codes whose bars did not
    /// decode. What counts as a code is [`bae_types::barcode`]'s to say.
    pub(crate) fn codes(&self) -> impl Iterator<Item = Barcode> + '_ {
        let detected = self.barcodes.iter().filter_map(|payload| Barcode::stated(payload));
        let printed = self.text_lines.iter().filter_map(|line| Barcode::printed(line));
        detected.chain(printed)
    }
}

/// An image the platform could not read at all, as opposed to one it read and
/// found nothing printed on. The pass over the candidate's artwork leaves it
/// out.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{detail}")]
pub struct ArtworkUnreadable {
    /// Why the image could not be read.
    pub detail: String,
}

// What the analyzer says of a failure is the platform's text, which stays on
// the device, so a report has the type alone.
kind_only_error!(name ArtworkUnreadable);

/// Called on blocking threads, several images at once.
pub trait ArtworkAnalyzer: Send + Sync {
    /// Read the image whose file holds `image`. An image with nothing on it
    /// reads as [`ArtworkAnalysis::empty`]; one that can't be decoded or
    /// prepared is [`ArtworkUnreadable`].
    fn analyze(&self, image: &[u8]) -> Result<ArtworkAnalysis, ArtworkUnreadable>;
}

#[cfg(test)]
#[path = "analyzer_tests.rs"]
mod tests;
