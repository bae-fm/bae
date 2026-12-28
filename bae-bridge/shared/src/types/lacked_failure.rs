//! Why the page of something the library lacks could not be read.

use bae_records::LackedFailure;

/// Why the page of an album or a work the library lacks has nothing of its catalog's to
/// show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeLackedFailure {
    /// The catalog did not answer, was busy, or the device has no network. bae reads
    /// again.
    Unreachable,
    /// The page is read from Discogs, and this device has no Discogs key.
    NeedsKey,
    /// Discogs refused the key.
    KeyRefused,
    /// The catalog has no such record.
    NoRecord,
    /// bae could not read what the catalog answered, or could not keep it.
    Unreadable,
}

impl BridgeLackedFailure {
    pub fn from_core(failure: LackedFailure) -> Self {
        match failure {
            LackedFailure::MayPass => Self::Unreachable,
            LackedFailure::NeedsKey => Self::NeedsKey,
            LackedFailure::KeyRefused => Self::KeyRefused,
            LackedFailure::NoRecord => Self::NoRecord,
            LackedFailure::Unreadable => Self::Unreadable,
        }
    }
}
