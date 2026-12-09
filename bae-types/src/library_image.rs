//! A library image as a client outside the app takes it.

use bae_util::content_type::ContentType;

/// A library image as a client outside the app takes it.
pub struct LibraryImage {
    /// The format the bytes are in.
    pub content_type: ContentType,
    pub bytes: Vec<u8>,
}
