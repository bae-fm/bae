//! Why a track's audio could not be read.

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
