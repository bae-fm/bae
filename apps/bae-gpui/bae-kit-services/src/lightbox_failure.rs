use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure},
    strings::Strings,
    BridgeError,
};

use crate::{ImageFailure, ImageResult};

#[derive(Debug, Clone)]
pub enum LightboxFailure {
    NoBytes,
    Read(BridgeError),
    Undecodable(String),
}

impl LightboxFailure {
    /// Why `answer` gives a lightbox no picture to show. There is none for a picture, or for a
    /// read that was cancelled or that ended as the library closes.
    pub fn from_answer(answer: &ImageResult) -> Option<Self> {
        match answer {
            Ok(Some(_)) => None,
            Ok(None) => Some(Self::NoBytes),
            Err(error) => Self::from_image(error.clone()),
        }
    }

    pub(crate) fn from_image(error: ImageFailure) -> Option<Self> {
        match error {
            ImageFailure::Read(BridgeError::Cancelled | BridgeError::ShuttingDown) => None,
            ImageFailure::Read(error) => Some(Self::Read(error)),
            ImageFailure::Decode(cause) => Some(Self::Undecodable(cause)),
        }
    }

    pub fn display_error(&self, strings: &Strings) -> Option<DisplayError> {
        match self {
            Self::Read(error) => error.display_error(strings),
            Self::NoBytes | Self::Undecodable(_) => None,
        }
    }

    pub fn offers_retry(&self) -> bool {
        match self {
            Self::NoBytes => true,
            Self::Read(error) => error.offers_retry(),
            Self::Undecodable(_) => false,
        }
    }
}
