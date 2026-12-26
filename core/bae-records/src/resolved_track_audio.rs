//! Why a track's audio could not be read.

use bae_diagnostics::{error_kind, ErrorFields, TypedError};
use bae_store::DbError;

/// Why a track's audio could not be read.
#[derive(Debug, thiserror::Error)]
pub enum TrackAudioError {
    /// The library holds no track by this id.
    #[error("Track not found: {0}")]
    TrackNotFound(String),
    #[error("No audio format for track: {0}")]
    NoAudioFormat(String),
    /// A segment names a release file the library doesn't hold.
    #[error("Audio file not found: {0}")]
    FileNotFound(String),
    /// A segment names a release file that states no audio facts.
    #[error("Audio segment names a file that is not audio: {0}")]
    NotAudio(String),
    #[error("No audio segments for track: {0}")]
    NoSegments(String),
    #[error(transparent)]
    Database(#[from] DbError),
}

impl TypedError for TrackAudioError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            TrackAudioError {
                TrackNotFound,
                NoAudioFormat,
                FileNotFound,
                NotAudio,
                NoSegments,
                Database
            }
        ));
        match self {
            Self::Database(error) => error.record(fields),
            Self::TrackNotFound(_)
            | Self::NoAudioFormat(_)
            | Self::FileNotFound(_)
            | Self::NotAudio(_)
            | Self::NoSegments(_) => {}
        }
    }
}
