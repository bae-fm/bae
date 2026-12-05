//! Why asking a catalog, or reading what it answered, failed.
//!
//! Wire-level errors are kept structurally rather than flattened to a string,
//! so a consumer that needs to tell a MusicBrainz timeout from a malformed
//! payload can read it off the chain.

use crate::catalog::Catalog;

#[derive(Debug, thiserror::Error)]
pub enum CatalogError {
    /// A MusicBrainz request failed. Network/Timeout/Provider{status}
    /// distinctions preserved from the wire.
    #[error("MusicBrainz request failed: {0}")]
    MusicBrainz(#[from] crate::musicbrainz::MusicBrainzError),

    /// A Wikidata request failed, with the same wire-level distinctions as
    /// a MusicBrainz one.
    #[error("Wikidata request failed: {0}")]
    Wikidata(#[from] crate::wikidata::WikidataError),

    /// A Discogs request failed. InvalidApiKey/NotFound preserved.
    #[error("Discogs request failed: {0}")]
    Discogs(#[from] crate::discogs::client::DiscogsError),

    /// A Discogs operation was requested but no API key is configured.
    #[error("Discogs API key not configured")]
    DiscogsNotConfigured,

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

    /// A catalog's image or an archive gallery could not be read.
    #[error(transparent)]
    RemoteImage(#[from] crate::remote_image::RemoteImageError),
}

impl CatalogError {
    /// The class a surface words this failure in: provider failures apart
    /// from data bae cannot read and its own faults.
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        use crate::musicbrainz::MusicBrainzError;
        use crate::wikidata::WikidataError;
        use bae_diagnostics::UiErrorCategory as C;
        match self {
            Self::SourceData { .. } | Self::InvalidKey(_) => C::ImportData,
            Self::DiscogsNotConfigured => C::Import,
            Self::MusicBrainz(error) => match error {
                MusicBrainzError::Other(_) => C::ImportData,
                MusicBrainzError::Request(_) => C::Internal,
                MusicBrainzError::NotFound(_)
                | MusicBrainzError::Network(_)
                | MusicBrainzError::Timeout
                | MusicBrainzError::Provider { .. } => C::Import,
            },
            Self::Wikidata(error) => match error {
                WikidataError::Other(_) => C::ImportData,
                WikidataError::Request(_) => C::Internal,
                WikidataError::NotFound(_)
                | WikidataError::Network(_)
                | WikidataError::Timeout
                | WikidataError::Provider { .. } => C::Import,
            },
            Self::Discogs(error) => error.category(),
            Self::RemoteImage(error) => error.category(),
        }
    }
}

impl crate::discogs::client::DiscogsError {
    /// The class a surface words a failed Discogs request in.
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        use bae_diagnostics::UiErrorCategory as C;
        use bae_util::http::TransportFailure;
        match self {
            Self::Serialization(_) => C::ImportData,
            Self::Transport(error)
                if TransportFailure::of(error) == TransportFailure::Unmakeable =>
            {
                C::Internal
            }
            Self::Transport(_) | Self::Provider { .. } | Self::InvalidApiKey | Self::NotFound => {
                C::Import
            }
        }
    }
}

impl crate::remote_image::RemoteImageError {
    /// The class a surface words a catalog's image that could not be read in.
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        use bae_diagnostics::UiErrorCategory as C;
        use bae_util::http::TransportFailure;
        match self {
            Self::Unusable { .. } => C::ImportData,
            Self::Transport { error, .. }
                if TransportFailure::of(error) == TransportFailure::Unmakeable =>
            {
                C::Internal
            }
            Self::Transport { .. } | Self::Status { .. } | Self::NoImage { .. } => C::Import,
            Self::CacheTask(_) | Self::CacheStore(_) => C::Internal,
        }
    }
}
