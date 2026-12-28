//! The words of a wait on a MusicBrainz that turns everyone away.

/// The key of the words that each wait on a MusicBrainz that turns everyone
/// away says: an import's preparation, an apply's read and a person's
/// sources.
pub const MUSICBRAINZ_BUSY_KEY: &str = "core.import.prepare.musicbrainz_busy";

/// [`MUSICBRAINZ_BUSY_KEY`], for a screen that hears of the wait as a flag.
#[uniffi::export]
pub fn bridge_musicbrainz_busy_key() -> String {
    MUSICBRAINZ_BUSY_KEY.to_string()
}
