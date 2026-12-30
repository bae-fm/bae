//! Why asking a catalog, or reading what it answered, failed.
//!
//! Wire-level errors are kept structurally rather than flattened to a string,
//! so a consumer that needs to tell a MusicBrainz timeout from a malformed
//! payload can read it off the chain.

use crate::catalog::Catalog;
use crate::discogs::client::DiscogsError;
use crate::musicbrainz::MusicBrainzError;
use crate::search::{
    artwork_failure, discogs_failure, musicbrainz_failure, wikidata_failure, RequestFailure,
};
use crate::wikidata::WikidataError;
use bae_diagnostics::UiErrorCategory;
use bae_diagnostics::{error_kind, ErrorFields, TypedError};

#[derive(Debug, thiserror::Error)]
pub enum CatalogError {
    /// A MusicBrainz request failed. Network/Timeout/Provider{status}
    /// distinctions preserved from the wire.
    #[error("MusicBrainz request failed: {0}")]
    MusicBrainz(#[from] MusicBrainzError),

    /// A Wikidata request failed, with the same wire-level distinctions as
    /// a MusicBrainz one.
    #[error("Wikidata request failed: {0}")]
    Wikidata(#[from] WikidataError),

    /// A Discogs request failed. InvalidApiKey/NotFound preserved.
    #[error("Discogs request failed: {0}")]
    Discogs(#[from] DiscogsError),

    /// A Discogs operation was requested but no API key is configured.
    #[error("Discogs API key not configured")]
    DiscogsNotConfigured,

    /// A search of a catalog whose sources are all switched off.
    #[error("{} is switched off in Import settings", catalog.display_name())]
    SwitchedOff { catalog: Catalog },

    /// The source responded, but its payload can't be mapped to a release (no
    /// artist credits, missing release_group, medium with no tracks, no track title, ...).
    ///
    /// The field is `catalog`, not `source`: thiserror reserves a field
    /// literally named `source` for the error-chain source, which a `Catalog`
    /// (not an `Error`) can't be.
    #[error("{} release data cannot be mapped: {detail}", catalog.as_str())]
    SourceData { catalog: Catalog, detail: String },

    /// A catalog's answer names a key whose page is not a valid address.
    #[error(transparent)]
    InvalidKey(#[from] crate::records::InvalidCatalogKey),

    /// A catalog's image, or the Cover Art Archive's list of an album's or a
    /// release's pictures, could not be read.
    #[error(transparent)]
    RemoteImage(#[from] crate::remote_image::RemoteImageError),
}

impl TypedError for CatalogError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            CatalogError {
                MusicBrainz,
                Wikidata,
                Discogs,
                DiscogsNotConfigured,
                SwitchedOff,
                SourceData,
                InvalidKey,
                RemoteImage
            }
        ));
        match self {
            Self::MusicBrainz(error) => error.record(fields),
            Self::Wikidata(error) => error.record(fields),
            Self::Discogs(error) => error.record(fields),
            Self::InvalidKey(error) => fields.cause(error),
            Self::RemoteImage(error) => error.record(fields),
            Self::DiscogsNotConfigured | Self::SwitchedOff { .. } | Self::SourceData { .. } => {}
        }
    }
}

impl CatalogError {
    /// Whether the catalog answered that it has no page under the id asked
    /// for, which is its answer and not a failure to give one.
    pub fn is_absent(&self) -> bool {
        matches!(
            self,
            Self::MusicBrainz(MusicBrainzError::NotFound(_))
                | Self::Wikidata(WikidataError::NotFound(_))
                | Self::Discogs(DiscogsError::NotFound)
        )
    }

    /// The catalog that failed; `None` for a picture's service.
    pub fn catalog(&self) -> Option<Catalog> {
        match self {
            Self::MusicBrainz(_) => Some(Catalog::MusicBrainz),
            Self::Wikidata(_) => Some(Catalog::Wikidata),
            Self::Discogs(_) | Self::DiscogsNotConfigured => Some(Catalog::Discogs),
            Self::SourceData { catalog, .. } | Self::SwitchedOff { catalog } => Some(*catalog),
            Self::InvalidKey(invalid) => Some(invalid.catalog),
            Self::RemoteImage(_) => None,
        }
    }

    /// The class a surface words this failure in: a catalog's failure to
    /// answer, or an answer bae cannot read, names the catalog, apart from
    /// bae's own faults.
    pub fn category(&self) -> UiErrorCategory {
        match self {
            Self::SourceData { catalog, .. } => {
                RequestFailure::Unreadable.category(catalog.display_name())
            }
            Self::InvalidKey(invalid) => {
                RequestFailure::Unreadable.category(invalid.catalog.display_name())
            }
            Self::DiscogsNotConfigured => UiErrorCategory::DiscogsKeyMissing,
            Self::SwitchedOff { .. } => UiErrorCategory::NoCatalogAsked,
            Self::MusicBrainz(error) => {
                musicbrainz_failure(error).category(Catalog::MusicBrainz.display_name())
            }
            Self::Wikidata(error) => {
                wikidata_failure(error).category(Catalog::Wikidata.display_name())
            }
            Self::Discogs(error) => error.category(),
            Self::RemoteImage(error) => error.category(),
        }
    }
}

impl DiscogsError {
    /// The class a surface words a failed Discogs request in.
    pub fn category(&self) -> UiErrorCategory {
        discogs_failure(self).category(Catalog::Discogs.display_name())
    }
}

impl crate::remote_image::RemoteImageError {
    /// The class a surface words this failure in: the failure of the service
    /// that serves the address, or an answer of it bae cannot read, names the
    /// service.
    pub fn category(&self) -> UiErrorCategory {
        artwork_failure(self).category(&self.service)
    }
}

#[cfg(test)]
#[path = "error_tests.rs"]
mod tests;
