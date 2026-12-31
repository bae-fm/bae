//! The images catalogs serve: the covers they offer a release, the image sets
//! behind each cover with its downscaled copies, and the download of an image
//! from its host.

use bae_diagnostics::{error_kind, Diagnostics, ErrorFields, TypedError};
use bae_util::content_type::ContentType;
use bae_util::http::TransportFailure;

mod archive;
mod covers;
mod fetch;

pub use archive::{musicbrainz_gallery, musicbrainz_group_gallery};
pub(crate) use covers::served_address;
pub(crate) use covers::states_a_picture;
pub use covers::{
    card_cover, musicbrainz_album_cover, musicbrainz_release_cover, push_unique_cover,
    push_unique_entry, ArchiveCover, CoverEntry,
};
pub use covers::{
    offered_covers, preferred_cover, served_by_discogs, service_of, CoverImageType, CoverLabel,
    CoverService, CoverStanding, DownscaledCopy, RemoteCover, RemoteImageSet, ARCHIVE,
};
pub use fetch::{send_image_request, ImageResponse};

/// One decoded provider image's original bytes and detected content type.
#[derive(Debug, Clone, PartialEq)]
pub struct RemoteImage {
    pub bytes: Vec<u8>,
    pub content_type: ContentType,
}

/// Why a catalog's image or an archive gallery could not be read, and which
/// service serves its address.
#[derive(thiserror::Error)]
#[error("{service}: {failure}")]
pub struct RemoteImageError {
    /// The service, by its own name ([`service_of`]).
    pub service: String,
    pub failure: RemoteImageFailure,
}

impl TypedError for RemoteImageError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(name RemoteImageError));
        self.failure.record(fields);
    }
}

impl RemoteImageError {
    /// The failure to read what is at `url`.
    pub fn at(url: &str, failure: RemoteImageFailure) -> Self {
        Self { service: service_of(url), failure }
    }

    /// Report this failure as a bug, under `operation`, which names what was
    /// asked for, when its request could not be made: a fault in the code
    /// that asked for the address. Any other failure is the host's or the
    /// network's, and reports nothing.
    pub fn report_own_fault(&self, operation: &'static str, diagnostics: &Diagnostics) {
        if let RemoteImageFailure::Transport { error, .. } = &self.failure {
            if TransportFailure::of(error) == TransportFailure::Unmakeable {
                diagnostics.report_bug(operation, self);
            }
        }
    }

    /// No image is served at `url`, where the caller needs one.
    pub fn no_image(url: &str) -> Self {
        Self::at(url, RemoteImageFailure::NoImage { url: url.to_string() })
    }
}

/// What went wrong reading a catalog's image or an archive gallery.
#[derive(thiserror::Error)]
pub enum RemoteImageFailure {
    /// What the host served is not a usable answer: bytes that are not an
    /// image bae can decode, a body over its size cap, a gallery document
    /// that does not parse.
    #[error("cover art failed: {detail}")]
    Unusable { detail: String },

    /// An artwork request got no answer: the connection, DNS, TLS, a timeout,
    /// a dropped body or a redirect bae does not follow — or reqwest would not
    /// build the request, which alone is bae's own fault. Whoever classifies
    /// the failure tells these apart by reading the error. `context` names
    /// what was being fetched.
    #[error("{context}: {}", bae_util::error_text::CauseChain(error))]
    Transport {
        context: &'static str,
        #[source]
        error: reqwest::Error,
    },

    /// An artwork host answered with a status that is not an image: a server
    /// error or a refusal.
    #[error("cover art request failed: {detail}")]
    Status { status: u16, detail: String },

    /// The host serves no image at `url`, where the caller needs one: the
    /// person picked an address nothing had said holds an image.
    #[error("no image is served at {url}")]
    NoImage { url: String },
}

impl TypedError for RemoteImageFailure {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(self, RemoteImageFailure { Unusable, Transport, Status, NoImage }));
        match self {
            Self::Transport { error, .. } => fields.cause(error),
            Self::Unusable { .. } | Self::Status { .. } | Self::NoImage { .. } => {}
        }
    }
}

impl std::fmt::Debug for RemoteImageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        bae_util::error_text::debug_as_text(f, "RemoteImageError", self)
    }
}

impl std::fmt::Debug for RemoteImageFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        bae_util::error_text::debug_as_text(f, "RemoteImageFailure", self)
    }
}

#[cfg(test)]
#[path = "remote_image_tests.rs"]
mod tests;
