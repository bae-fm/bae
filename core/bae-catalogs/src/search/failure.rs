//! How a catalog's error reads as a lookup failure: what the catalog or
//! artwork host answered with is theirs, and what bae met on its own side is
//! bae's.

use crate::discogs::client::DiscogsError;
use crate::musicbrainz::MusicBrainzError;
use crate::remote_image::{RemoteImageError, RemoteImageFailure};
use crate::wikidata::WikidataError;
use crate::CatalogError;
use crate::{Failure, InternalFailure, LookupFailure};
use bae_diagnostics::UiErrorCategory;
use bae_util::http::TransportFailure;
use tracing::warn;

/// Whose failure the error of a catalog request is.
pub(crate) enum RequestFailure {
    /// The catalog's: it sent no answer, or an error for one.
    Catalog(LookupFailure),
    /// The catalog answered, with something bae cannot read.
    Unreadable,
    /// None of the catalog's failures, such as a request bae could not build,
    /// by the class a surface words it in.
    Other(UiErrorCategory),
}

impl RequestFailure {
    fn lookup_failure(self) -> Option<LookupFailure> {
        match self {
            Self::Catalog(failure) => Some(failure),
            Self::Unreadable | Self::Other(_) => None,
        }
    }

    /// The class a surface words this failure of a request to `catalog` in.
    pub(crate) fn category(self, catalog: &str) -> UiErrorCategory {
        match self {
            Self::Catalog(failure) => {
                UiErrorCategory::CatalogLookupFailed { catalog: catalog.to_owned(), failure }
            }
            Self::Unreadable => {
                UiErrorCategory::CatalogAnswerUnreadable { catalog: catalog.to_owned() }
            }
            Self::Other(category) => category,
        }
    }
}

/// Whose failure a MusicBrainz error is. A release it does not have is its
/// answer, as a 404; a disc ID it does not know never reaches here — callers
/// read that as no matches.
pub(crate) fn musicbrainz_failure(error: &MusicBrainzError) -> RequestFailure {
    match error {
        MusicBrainzError::Network(_) => RequestFailure::Catalog(LookupFailure::Network),
        MusicBrainzError::Timeout => RequestFailure::Catalog(LookupFailure::Timeout),
        MusicBrainzError::Provider { status, .. } => {
            RequestFailure::Catalog(LookupFailure::Provider { status: *status })
        }
        MusicBrainzError::NotFound(_) => {
            RequestFailure::Catalog(LookupFailure::Provider { status: Some(404) })
        }
        MusicBrainzError::ErrorAnswer(_) => {
            RequestFailure::Catalog(LookupFailure::Provider { status: None })
        }
        MusicBrainzError::Request(_) => RequestFailure::Other(UiErrorCategory::Internal),
        MusicBrainzError::Redirected(_) => {
            RequestFailure::Catalog(LookupFailure::Provider { status: None })
        }
        MusicBrainzError::NothingAsked(_) => RequestFailure::Other(UiErrorCategory::Internal),
        MusicBrainzError::Other(_) => RequestFailure::Unreadable,
        // MusicBrainz's 503 to everyone.
        MusicBrainzError::TurnedAway => {
            RequestFailure::Catalog(LookupFailure::Provider { status: Some(503) })
        }
    }
}

/// Whose failure a Wikidata error is.
pub(crate) fn wikidata_failure(error: &WikidataError) -> RequestFailure {
    match error {
        WikidataError::Network(_) => RequestFailure::Catalog(LookupFailure::Network),
        WikidataError::Timeout => RequestFailure::Catalog(LookupFailure::Timeout),
        WikidataError::Provider { status, .. } => {
            RequestFailure::Catalog(LookupFailure::Provider { status: *status })
        }
        WikidataError::NotFound(_) => {
            RequestFailure::Catalog(LookupFailure::Provider { status: Some(404) })
        }
        WikidataError::Request(_) => RequestFailure::Other(UiErrorCategory::Internal),
        WikidataError::Redirected(_) | WikidataError::Api { .. } => {
            RequestFailure::Catalog(LookupFailure::Provider { status: None })
        }
        WikidataError::Other(_) => RequestFailure::Unreadable,
    }
}

/// Whose failure a Discogs error is.
pub(crate) fn discogs_failure(error: &DiscogsError) -> RequestFailure {
    match error {
        DiscogsError::Transport(error) => transport_failure(error),
        DiscogsError::Provider { status, .. } => {
            RequestFailure::Catalog(LookupFailure::Provider { status: Some(status.as_u16()) })
        }
        DiscogsError::InvalidApiKey => {
            RequestFailure::Catalog(LookupFailure::Provider { status: Some(401) })
        }
        DiscogsError::NotFound => {
            RequestFailure::Catalog(LookupFailure::Provider { status: Some(404) })
        }
        DiscogsError::Serialization(_) => RequestFailure::Unreadable,
    }
}

/// Whose failure an artwork host's error is. An address with no image where
/// the caller needed one is the host's answer, as a 404.
pub(crate) fn artwork_failure(error: &RemoteImageError) -> RequestFailure {
    match &error.failure {
        RemoteImageFailure::Transport { error, .. } => transport_failure(error),
        RemoteImageFailure::Status { status, .. } => {
            RequestFailure::Catalog(LookupFailure::Provider { status: Some(*status) })
        }
        RemoteImageFailure::Unusable { .. } => RequestFailure::Unreadable,
        RemoteImageFailure::NoImage { .. } => {
            RequestFailure::Catalog(LookupFailure::Provider { status: Some(404) })
        }
    }
}

/// Whose failure a request that got no usable answer is. bae's own is a
/// request reqwest would not build; a redirect loop is the host's.
fn transport_failure(error: &reqwest::Error) -> RequestFailure {
    match TransportFailure::of(error) {
        TransportFailure::Unmakeable => RequestFailure::Other(UiErrorCategory::Internal),
        TransportFailure::Redirected => {
            RequestFailure::Catalog(LookupFailure::Provider { status: None })
        }
        TransportFailure::Timeout => RequestFailure::Catalog(LookupFailure::Timeout),
        TransportFailure::Status(status) => {
            RequestFailure::Catalog(LookupFailure::Provider { status: Some(status) })
        }
        TransportFailure::Network => RequestFailure::Catalog(LookupFailure::Network),
    }
}

/// Why a MusicBrainz lookup did not answer: its failure, or bae's own.
pub(crate) fn mb_failure(e: &MusicBrainzError, what: &str) -> Failure {
    lookup_or_internal(musicbrainz_failure(e).lookup_failure(), what, e)
}

/// A provider's failure, warned with the error that carried it — the typed
/// failure a surface renders keeps no cause, so this is where the DNS, TLS or
/// status behind it is recorded — or bae's own, logged as an internal one.
pub fn lookup_or_internal(
    failure: Option<LookupFailure>,
    what: &str,
    error: &dyn std::fmt::Display,
) -> Failure {
    match failure {
        Some(failure) => {
            warn!("{what}: {error}");
            Failure::Lookup(failure)
        }
        None => Failure::Internal(InternalFailure::logged(what, error)),
    }
}

/// The failure a catalog answered with, or `None` for an error bae met on its
/// own side: a request it could not build, an answer it could not parse.
pub fn provider_failure(error: &CatalogError) -> Option<LookupFailure> {
    match error {
        CatalogError::MusicBrainz(error) => musicbrainz_failure(error).lookup_failure(),
        CatalogError::Wikidata(error) => wikidata_failure(error).lookup_failure(),
        CatalogError::Discogs(error) => discogs_failure(error).lookup_failure(),
        CatalogError::RemoteImage(error) => remote_image_failure(error),
        CatalogError::DiscogsNotConfigured
        | CatalogError::SwitchedOff { .. }
        | CatalogError::SourceData { .. }
        | CatalogError::InvalidKey(_) => None,
    }
}

/// The failure an artwork host answered with, or `None` for what bae cannot
/// read or met on its own side: bytes that are not an image, a request it could
/// not build.
pub fn remote_image_failure(error: &RemoteImageError) -> Option<LookupFailure> {
    artwork_failure(error).lookup_failure()
}

#[cfg(test)]
#[path = "failure_tests.rs"]
mod tests;
