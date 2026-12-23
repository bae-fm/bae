use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure},
    strings::Strings,
    BridgeError,
};

use crate::ImageFailure;

#[derive(Debug, Clone)]
pub enum LightboxFailure {
    NoBytes,
    Read(BridgeError),
    Undecodable(String),
    /// A bug in the viewer, which went to the bug report.
    Bug,
}

impl LightboxFailure {
    /// Why `error` gives a lightbox no picture to show. There is no reason for a read that was
    /// cancelled or that ended as the library closes.
    pub fn from_image(error: ImageFailure) -> Option<Self> {
        match error {
            ImageFailure::Read(BridgeError::Cancelled | BridgeError::ShuttingDown) => None,
            ImageFailure::Read(error) => Some(Self::Read(error)),
            ImageFailure::Decode(cause) => Some(Self::Undecodable(cause)),
        }
    }

    pub fn display_error(&self, strings: &Strings) -> Option<DisplayError> {
        match self {
            Self::Read(error) => error.display_error(strings),
            Self::NoBytes | Self::Undecodable(_) | Self::Bug => None,
        }
    }

    pub fn offers_retry(&self) -> bool {
        match self {
            Self::NoBytes => true,
            Self::Read(error) => error.offers_retry(),
            Self::Undecodable(_) | Self::Bug => false,
        }
    }
}
