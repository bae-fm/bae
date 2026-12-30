//! How far the artwork pass has got. Not part of [`Signals`](super::Signals),
//! since a stored snapshot has no pass to report on, so it rides beside the
//! snapshot on the `SignalsUpdated` event.

use bae_catalogs::InternalFailure;

/// Which image of its artwork a pass is reading: the `position`th of
/// `total`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArtworkImageNumber {
    pub position: u32,
    pub total: u32,
}

impl ArtworkScan {
    /// The image being read, while the pass reads one.
    pub fn reading_image(&self) -> Option<ArtworkImageNumber> {
        match self {
            Self::Reading { position, total, .. } => {
                Some(ArtworkImageNumber { position: *position, total: *total })
            }
            Self::Absent | Self::Unread | Self::Done { .. } | Self::Failed { .. } => None,
        }
    }
}

/// The artwork pass over a candidate's images.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArtworkScan {
    /// Nothing to read: no images.
    Absent,
    /// There are images and the run left them unread, having neither their
    /// stored clues nor a reading of them: the signals beside this are the
    /// ones that need no picture.
    Unread,
    /// Reading the `position`th of `total`. `current` is the image's
    /// candidate-relative path, and `None` for a library release's image.
    Reading {
        current: Option<String>,
        position: u32,
        total: u32,
    },
    Done {
        total: u32,
    },
    /// The extraction that would have read the images failed whole.
    Failed {
        failure: InternalFailure,
    },
}
